"""Drive the real Tauri webview and Rust IPC on disposable synthetic data."""
import argparse
import json
import os
import pathlib
import shutil
import subprocess
import tempfile
import time
import sys
import urllib.request

from selenium import webdriver
from selenium.common.exceptions import ElementClickInterceptedException, ElementNotInteractableException, StaleElementReferenceException, TimeoutException
from selenium.webdriver.common.by import By
from selenium.webdriver.common.options import ArgOptions
from selenium.webdriver.remote.file_detector import UselessFileDetector
from selenium.webdriver.support.ui import WebDriverWait

from test_ssh import SSHFixture, probe_public_host
from ssh_agent_fixture import SSHAgent
from test_git import encrypted_files, fixture, inventory, git
from test_remote import HTTPSFixture, TOKEN, USERNAME
from test_discovery import DiscoveryFixture
from test_migration import ProviderFixture
from test_new_migration import CreationFixture


class Options(ArgOptions):
    @property
    def default_capabilities(self):
        return {}


def native_driver():
    if os.name != "nt":
        return os.environ.get("RS_WEBKIT_DRIVER") or shutil.which("WebKitWebDriver")
    for path in [os.environ.get("RS_EDGE_DRIVER"), shutil.which("msedgedriver"),
                 str(pathlib.Path(os.environ.get("EDGEWEBDRIVER", "C:/SeleniumWebDrivers/EdgeDriver")) / "msedgedriver.exe"),
                 "C:/WebDrivers/Edge/msedgedriver.exe"]:
        if path and pathlib.Path(path).is_file():
            return path
    raise RuntimeError("Matching WebView2/Edge driver is required for the native Windows test")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("application", type=pathlib.Path)
    parser.add_argument("--screenshot", type=pathlib.Path)
    parser.add_argument("--smoke", action="store_true", help="Only launch and check the installed native UI")
    args = parser.parse_args()
    if args.smoke:
        return desktop_workflow(args, None)
    with SSHAgent() as agent:
        desktop_workflow(args, agent)


def desktop_workflow(args, agent):
    application = args.application.resolve()
    server = subprocess.Popen(["tauri-driver", "--native-driver", native_driver()])
    driver = None
    try:
        # The intermediary listens before its native child is necessarily
        # ready. Wait for both HTTP endpoints, not just the first TCP socket.
        for _ in range(300):
            try:
                for port in (4445, 4444):
                    with urllib.request.urlopen(f"http://127.0.0.1:{port}/status", timeout=1) as response:
                        assert response.status == 200
                break
            except (OSError, AssertionError):
                assert server.poll() is None, "WebDriver exited; inspect its inherited diagnostics above"
                time.sleep(.1)
        else:
            raise TimeoutError("Native WebDriver did not become ready")
        options = Options()
        options.set_capability("tauri:options", {"application": str(application)})
        # This is a local native driver, not Selenium Grid. Existing backup
        # paths are text input, not files to upload to a remote test machine.
        driver = webdriver.Remote(command_executor="http://127.0.0.1:4444", options=options, file_detector=UselessFileDetector())
        driver.set_window_size(1360, 1040)
        if os.environ.get("RS_EXPECT_UNIT_SCALE")=="1":
            assert driver.execute_script("return window.devicePixelRatio")==1,"RPM virtual display must use 96 DPI for WebKit pointer coordinates"
        wait = WebDriverWait(driver, 120, ignored_exceptions=(StaleElementReferenceException, ElementClickInterceptedException, ElementNotInteractableException))

        def click(text):
            print("Desktop control:", text, flush=True)
            def attempt(d):
                for element in d.find_elements(By.TAG_NAME, "button"):
                    label=(element.get_attribute("aria-label") or element.text or element.get_attribute("textContent") or "").strip()
                    if label == text and element.is_enabled() and element.is_displayed():
                        d.execute_script("arguments[0].scrollIntoView({block:'center'});",element)
                        element.click()
                        return True
                return False
            wait.until(attempt)

        def submit_modal():
            def attempt(d):
                button=d.find_element(By.CSS_SELECTOR,'.modal-footer button:not([type]), .modal-footer button[type="submit"]')
                d.execute_script("arguments[0].scrollIntoView({block:'center'});",button)
                if button.is_enabled() and button.is_displayed():button.click();return True
                return False
            wait.until(attempt)

        def fill(label, value):
            # Set through the native prototype (not React's own value tracker)
            # and dispatch input/change, so controlled state receives the edit.
            # This changes DOM input only; real form handlers and Rust IPC run.
            def replace(d):
                element=d.find_element(By.CSS_SELECTOR,f'input[aria-label="{label}"]')
                d.execute_script("""
                    const input=arguments[0],value=arguments[1];
                    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(input,value);
                    input.dispatchEvent(new Event('input',{bubbles:true}));
                    input.dispatchEvent(new Event('change',{bubbles:true}));
                """,element,str(value))
                return element.get_attribute("value")==str(value)
            wait.until(replace, message="Native input did not retain requested value: "+label)

        def set_checkbox(label, checked):
            def replace(d):
                element=d.find_element(By.CSS_SELECTOR,f'input[aria-label="{label}"]')
                if not element.is_enabled():return False
                d.execute_script("arguments[0].scrollIntoView({block:'center'});",element)
                if element.is_selected()!=checked:element.click()
                return element.is_selected()==checked
            wait.until(replace,message="Native checkbox did not retain requested state: "+label)

        def select_value(label, value):
            # Like fill(), change the DOM control through its native setter
            # and real React change handler. WebKit option-click selection can
            # retain its selected-option state after a controlled form reset.
            def replace(d):
                element=d.find_element(By.CSS_SELECTOR,f'select[aria-label="{label}"]')
                d.execute_script("""
                    Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set.call(arguments[0],arguments[1]);
                    arguments[0].dispatchEvent(new Event('change',{bubbles:true}));
                """,element,value)
                return element.get_attribute("value")==value
            wait.until(replace,message="Native select did not retain requested value: "+label)

        def status():
            return driver.execute_async_script("const done=arguments[0]; window.__TAURI_INTERNALS__.invoke('get_status').then(done).catch(e=>done({error:String(e)}));")

        def navigate(destination):
            if destination in ("Migration plans","New migrations","Migration history"):
                click("Transfers")
                click({"Migration plans":"Compare","New migrations":"Migrate","Migration history":"History"}[destination])
            elif destination == "Backups":
                click("Archive"); click("Backups")
            else:
                click({"Repositories":"Archive","Overview":"Home"}.get(destination,destination))

        last_job = 0

        def completed(expected="completed"):
            nonlocal last_job
            result = wait.until(lambda _: (state if not state["busy"] and state["jobs"][0]["id"] > last_job else False) if (state := status()).get("jobs") else False)
            assert result["jobs"][0]["state"] == expected, {"job":result["jobs"][0],"migrationResult":result.get("migrationResult")}
            last_job = result["jobs"][0]["id"]
            print("Completed desktop job:", result["jobs"][0]["label"], flush=True)
            return result

        wait.until(lambda _: driver.find_elements(By.CSS_SELECTOR, ".page-heading h1"))
        assert "Browser preview" not in driver.find_element(By.TAG_NAME, "body").text
        text_width=driver.execute_script("const c=document.createElement('canvas').getContext('2d'); c.font=getComputedStyle(document.body).font; return c.measureText('Archive').width")
        assert text_width>20,"No usable UI text font: install the desktop package's sans-serif font dependency"
        expected_version=json.loads((pathlib.Path(__file__).resolve().parents[1] / "apps/desktop/package.json").read_text())["version"]
        assert status()["version"]==expected_version, "Native/installed app version differs from the requested build"
        for label,theme in (("Light theme","light"),("Dark theme","dark"),("AMOLED theme","amoled")):
            click(label)
            wait.until(lambda _: driver.execute_script("return document.documentElement.dataset.theme")==theme)
        assert driver.execute_script("return getComputedStyle(document.body).backgroundColor")=="rgb(0, 0, 0)"
        click("Dark theme")
        if args.smoke:
            assert status()["vault"] is None
            navigate("Settings");click("Check readiness");result=completed()
            assert result["readiness"]["schema"]==1
            assert any(row["code"]=="git_supported" for row in result["readiness"]["checks"]),result["readiness"]
            assert not result["readiness"]["captureReady"]
            with tempfile.TemporaryDirectory(prefix="rs-installed-vault-") as temporary:
                location=pathlib.Path(temporary);password="synthetic installed desktop passphrase"
                navigate("Overview");click("Create new vault")
                fill("Vault location",location/"vault");fill("Vault passphrase",password);fill("Confirm passphrase",password);click("Create vault");completed()
                navigate("Backups");click("Create backup");fill("Backup destination",location/"portable.rsbackup");submit_modal();completed()
                click("Lock vault");wait.until(lambda _:status()["vault"] is None)
                click("Restore backup");fill("Encrypted backup",location/"portable.rsbackup");fill("New vault location",location/"restored");fill("Original vault passphrase",password);click("Restore vault");restored=completed()
                assert restored["vault"]["itemCount"]==0
                click("Lock vault");wait.until(lambda _:status()["vault"] is None)
            print("Installed native desktop readiness, encrypted vault/backup/recovery, themes and lock passed.")
            return
        parent = pathlib.Path(os.environ.get("RS_ENCRYPTED_PARENT", tempfile.gettempdir()))
        with tempfile.TemporaryDirectory(prefix="rs-native-ui-") as temporary, tempfile.TemporaryDirectory(prefix="rs-native-encrypted-", dir=parent) as encrypted:
            root = pathlib.Path(temporary)
            vault = root / "vault"
            work = pathlib.Path(encrypted) / "workspace"
            source = fixture(root / "source")
            from test_lfs import local_history
            lfs_objects=local_history(source)
            password = "synthetic desktop passphrase"
            click("Create new vault")
            fill("Vault location", vault); fill("Vault passphrase", password); fill("Confirm passphrase", password)
            click("Create vault"); completed()
            click("Lock vault"); wait.until(lambda _: status()["vault"] is None)
            click("Unlock vault"); fill("Vault location", vault); fill("Vault passphrase", password)
            # The overview also has an Unlock vault action outside the dialog.
            submit_modal(); completed()
            click("Set up workspace")
            if os.name=="nt":
                click("Create encrypted working folder")
                storage=completed();work=pathlib.Path(storage["workspace"]["path"])
                assert storage["workspace"]["encryption"]=="WindowsEfs"
            else:
                click("Use an existing encrypted folder");click("Create workspace")
                fill("Encrypted workspace", work);click("Verify workspace");completed()
            navigate("Settings");click("Check readiness");readiness_result=completed()["readiness"]
            assert readiness_result["captureReady"] and readiness_result["availableBytes"]>0,readiness_result
            assert str(work) not in json.dumps(readiness_result)
            navigate("Overview")
            click("Capture repository"); fill("Snapshot name", "synthetic-desktop-history"); fill("Local repository", source)
            driver.find_element(By.CSS_SELECTOR,'input[aria-label="Include Git LFS payloads"]').click()
            # The background page action is obscured; select the dialog submit.
            submit_modal()
            completed()
            assert status()["vault"]["itemCount"] == 1
            navigate("Repositories")
            wait.until(lambda d:len(d.find_elements(By.CSS_SELECTOR,'.repository-card'))==1)
            click("Migrate")
            wait.until(lambda d:d.find_element(By.CSS_SELECTOR,'input[aria-label="New migration source"]').get_attribute("value")=="synthetic-desktop-history")
            click("Browse saved snapshots")
            wait.until(lambda d:d.find_elements(By.CSS_SELECTOR,'.snapshot-option'))
            driver.find_element(By.CSS_SELECTOR,'.snapshot-option').click()
            assert driver.find_element(By.CSS_SELECTOR,'input[aria-label="New migration source"]').get_attribute("value")=="synthetic-desktop-history"
            navigate("Repositories")
            click("Restore")
            destination = work / "restored.git"
            fill("New bare repository", destination); click("Restore repository"); completed()
            assert inventory(source) == inventory(destination)
            encrypted_files(work)
            with HTTPSFixture(root / "remote-server") as remote:
                click("Capture repository"); click("HTTPS remote")
                fill("Snapshot name", "synthetic-remote-history"); fill("HTTPS clone URL", remote.url)
                click("Username & token"); fill("Repository username", USERNAME); fill("Repository access token", TOKEN)
                fill("Custom CA file (optional)", remote.certificate)
                submit_modal()
                result = completed()
                report = result["jobs"][0]["result"]
                assert report["inventory"]["headSubmodules"] == report["inventory"]["headLfsPointers"] == 1
                assert result["vault"]["itemCount"] == 2
                assert TOKEN not in json.dumps(result)
                click("Activity")
                wait.until(lambda d: any(remote.url in element.text for element in d.find_elements(By.CSS_SELECTOR, ".capture-result")))
                navigate("Repositories"); click("Capture repository"); click("HTTPS remote")
                fill("Snapshot name", "cancelled-remote"); fill("HTTPS clone URL", remote.url.replace("/project.git", "/slow.git"))
                fill("Custom CA file (optional)", remote.certificate)
                submit_modal()
                wait.until(lambda _: any(path.startswith("/slow.git/") for _, path in remote.requests))
                click("Cancel"); completed("cancelled")
                assert status()["vault"]["itemCount"] == 2
                encrypted_files(work)
            cancellation_samples=[]
            for stage in ("batch-headers","batch-body","headers","body"):
                with HTTPSFixture(root/("lfs-cancel-"+stage),lfs=True) as remote:
                    if stage=="headers":remote.lfs_delay=4.0
                    elif stage=="body":remote.lfs_body_delay=4.0
                    elif stage=="batch-headers":remote.lfs_batch_delay=4.0
                    else:remote.lfs_batch_body_delay=4.0
                    navigate("Repositories");click("Capture repository");click("HTTPS remote")
                    fill("Snapshot name","cancelled-lfs-"+stage);fill("HTTPS clone URL",remote.url)
                    click("Username & token");fill("Repository username",USERNAME);fill("Repository access token",TOKEN)
                    fill("Custom CA file (optional)",remote.certificate)
                    driver.find_element(By.CSS_SELECTOR,'input[aria-label="Include Git LFS payloads"]').click()
                    submit_modal();wait.until(lambda _:stage in remote.lfs_stalls)
                    started=time.perf_counter();click("Cancel");completed("cancelled")
                    elapsed=time.perf_counter()-started
                    remote.wait_lfs_idle();assert elapsed<2.0 and status()["vault"]["itemCount"]==2
                    assert remote.lfs_peak<=4 and len(remote.lfs_transfers)<=4
                    encrypted_files(work)
                    cancellation_samples.append({"stage":stage,"injectedDelaySeconds":4,"cancelToCompletionSeconds":round(elapsed,6),"peakRequests":remote.lfs_peak,"published":False})
            print("LFS_CANCELLATION_JSON="+json.dumps({"schema":1,"platform":sys.platform,"samples":cancellation_samples},separators=(",",":")),flush=True)
            with ProviderFixture(root / "provider-server") as provider_server:
                navigate("Migration plans")
                for provider_name in ("github", "gitlab"):
                    provider_server.provider=provider_name
                    provider_server.prefix="/platform" if provider_name=="gitlab" else ""
                    provider_server.repo_reads=0
                    set_checkbox("Verify full Git ancestry",False)
                    provider_server.allow_fetch=False
                    from selenium.webdriver.support.ui import Select
                    Select(driver.find_element(By.CSS_SELECTOR, 'select[aria-label="Destination provider"]')).select_by_value(provider_name)
                    box=driver.find_element(By.CSS_SELECTOR, 'input[aria-label="Self-hosted instance"]')
                    if not box.is_selected(): box.click()
                    fill("Plan source snapshot", "synthetic-desktop-history")
                    fill("Destination repository", provider_server.project)
                    fill("Destination instance", provider_server.instance)
                    fill("Destination access token", TOKEN)
                    fill("Destination Git username", USERNAME)
                    fill("Destination CA bundle", provider_server.certificate)
                    click("Prepare read-only plan")
                    result=completed()
                    assert not result["plan"]["blockers"], result["plan"]
                    assert result["plan"]["rows"]>0 and "rows" not in result["jobs"][0]
                    assert result["vault"]["itemCount"]==2
                    assert TOKEN not in json.dumps(result)
                    wait.until(lambda d:d.find_elements(By.CSS_SELECTOR,'section[aria-label="Migration plan result"]'))
                    assert driver.find_element(By.CSS_SELECTOR,'input[aria-label="Destination access token"]').get_attribute("value")==""
                    assert "Write authorization unproven" in driver.find_element(By.TAG_NAME,"body").text
                    set_checkbox("Verify full Git ancestry",True)
                    provider_server.allow_fetch=True
                    fill("Destination access token",TOKEN);click("Prepare read-only plan");graph_result=completed()
                    assert graph_result['plan']['sourceVerification']=='verified_git_object_graph' and not graph_result['plan']['blockers'],graph_result['plan']
                    assert graph_result['plan']['executionSupported'] is False and graph_result['vault']['itemCount']==2
                    assert TOKEN not in json.dumps(graph_result)
                    wait.until(lambda d:'verified git object graph' in d.find_element(By.CSS_SELECTOR,'section[aria-label="Migration plan result"]').text)
                    assert not list(work.glob('.rs-git-*'))
                    set_checkbox("Verify full Git ancestry",False)
                    provider_server.allow_fetch=False

                for stall in ("slow-api", "slow-api-body"):
                    provider_server.mode=stall
                    provider_server.external_requests.clear()
                    fill("Destination access token",TOKEN)
                    click("Prepare read-only plan")
                    wait.until(lambda _:provider_server.external_requests)
                    cancel_started=time.monotonic()
                    click("Cancel"); completed("cancelled")
                    assert time.monotonic()-cancel_started<2.0, "Stalled provider API cancellation exceeded two seconds"
                    assert status()["plan"] is None, "Cancelled preparation retained an old plan"
                provider_server.mode="normal"
                fill("Destination access token",TOKEN)
                click("Prepare read-only plan"); completed()
                assert status()["plan"] is not None, "Cannot prepare a new plan after cancellation"
                encrypted_files(work)
            if args.screenshot:
                args.screenshot.parent.mkdir(parents=True, exist_ok=True)
                driver.save_screenshot(str(args.screenshot))
            navigate("Backups"); click("Create backup")
            backup = root / "portable.rsbackup"
            fill("Backup destination", backup)
            submit_modal()
            completed(); assert backup.is_file()
            click("Verify backup"); fill("Encrypted backup", backup); fill("Original vault passphrase", password)
            submit_modal(); completed()
            assert status()["plan"] is not None, "Lock test must begin with a populated plan"
            click("Lock vault"); wait.until(lambda _: status()["vault"] is None)
            assert status()["plan"] is None, "Lock retained decrypted migration plan"
            assert all(job["result"] is None for job in status()["jobs"]), "Lock retained decrypted remote provenance"
            click("Restore backup"); fill("Encrypted backup", backup); fill("New vault location", root / "restored-vault"); fill("Original vault passphrase", password)
            click("Restore vault"); completed()
            assert status()["vault"]["itemCount"] == 2
            click("Lock vault"); wait.until(lambda _: status()["vault"] is None)
            navigate("Overview");click("Unlock vault");fill("Vault location",root / "restored-vault");fill("Vault passphrase",password)
            submit_modal();completed()
            # Recovery deliberately omits the optional encrypted type cache.
            navigate("Repositories");click("Inspect record types");completed()
            navigate("New migrations")
            from selenium.webdriver.support.ui import Select
            for provider_name in ("github","gitlab"):
                with CreationFixture(root/("creation-"+provider_name),provider_name) as target:
                    Select(driver.find_element(By.CSS_SELECTOR,'select[aria-label="New migration provider"]')).select_by_value(provider_name)
                    fill("New migration source","synthetic-desktop-history");fill("New migration instance",target.instance)
                    fill("New migration repository",target.project);fill("New migration token",TOKEN)
                    fill("New migration username",USERNAME);fill("New migration CA",target.certificate)
                    click("Prepare private migration");review=completed()
                    assert review["newMigration"]["repository"]==target.project
                    assert TOKEN not in json.dumps(review)
                    fill("Execute migration token",TOKEN);fill("Confirm new repository",target.project)
                    click("Create private repository and migrate")
                    try:done=completed()
                    except AssertionError:
                        # Controlled fixture metadata only: no credentials or response bodies.
                        print("SYNTHETIC_MIGRATION_DIAGNOSTIC="+json.dumps({"provider":provider_name,"migrationResult":status().get("migrationResult"),"lfsMethods":[method for method,_ in target.lfs_transfers],"pushes":len(target.pushes),"apiMethods":[[method,path] for method,path,_ in target.api_calls]},separators=(",",":")),flush=True)
                        from test_remote import probe_synthetic_git
                        probe_synthetic_git(target,work)
                        raise
                    assert done["migrationResult"]["state"]=="verified",done["migrationResult"]
                    wait.until(lambda d:d.find_elements(By.CSS_SELECTOR,'section[aria-label="Private migration result"]'))
                    assert len(target.pushes)==2
                    assert target.lfs_store==lfs_objects
                    api_start=len(target.api_calls)
                    navigate("Migration history")
                    click("Inspect migration "+review["newMigration"]["id"])
                    saved=completed()
                    assert saved["migrationHistory"]["state"]=="verified"
                    wait.until(lambda d:d.find_elements(By.CSS_SELECTOR,'section[aria-label="Saved migration details"]'))
                    fill("Reconciliation token",TOKEN);fill("Reconciliation username",USERNAME);fill("Reconciliation CA",target.certificate)
                    click("Observe destination and save encrypted report")
                    observed=completed()
                    assert observed["migrationHistory"]["reconciliations"][0]["state"]=="matches_recorded_refs",observed["migrationHistory"]
                    assert all(method=="GET" for method,_,_ in target.api_calls[api_start:])
                    assert len(target.pushes)==2 and TOKEN not in json.dumps(observed)
                    navigate("New migrations")
            for stage in ("upload","verify"):
                with CreationFixture(root/("lfs-cancel-"+stage),"github") as target:
                    if stage=="upload":target.lfs_upload_delay=4.0
                    else:target.lfs_verify_delay=4.0
                    navigate("New migrations")
                    Select(driver.find_element(By.CSS_SELECTOR,'select[aria-label="New migration provider"]')).select_by_value("github")
                    fill("New migration source","synthetic-desktop-history");fill("New migration instance",target.instance)
                    fill("New migration repository",target.project);fill("New migration token",TOKEN)
                    fill("New migration username",USERNAME);fill("New migration CA",target.certificate)
                    click("Prepare private migration");review=completed()
                    fill("Execute migration token",TOKEN);fill("Confirm new repository",target.project)
                    click("Create private repository and migrate")
                    wait.until(lambda _:stage in target.lfs_stalls)
                    started=time.perf_counter();click("Cancel");cancelled=completed("cancelled")
                    elapsed=time.perf_counter()-started
                    assert elapsed<2.0,(stage,elapsed)
                    assert cancelled["migrationResult"]["state"]=="cancelled_needs_attention"
                    assert cancelled["migrationResult"]["lastPhase"]=="lfs_transfer_outcome_unknown"
                    assert not target.pushes,"LFS cancellation published Git refs"
                    assert TOKEN not in json.dumps(cancelled)
                    assert sum(method=="POST" and path.endswith("user/repos") for method,path,_ in target.api_calls)==1
                    target.wait_lfs_idle()
                    encrypted_files(work)
                    print("LFS_MUTATION_CANCELLATION_JSON="+json.dumps({"stage":stage,"cancelToCompletionSeconds":round(elapsed,6),"gitPushes":0,"state":"cancelled_needs_attention"}),flush=True)
            navigate("Overview")
            def wait_ssh_fingerprint(expected):
                # Only the disposable local SSH fixture is in this form. Fail
                # with its public discovery result rather than a bare timeout.
                def ready(d):
                    errors = [e.text for e in d.find_elements(By.CSS_SELECTOR, '.ssh-host-review .form-error') if e.is_displayed()]
                    if errors:
                        probe_public_host(ssh)
                        raise AssertionError(f"Synthetic SSH host discovery failed: {errors}")
                    keys = d.find_elements(By.CSS_SELECTOR, '.ssh-fingerprint')
                    if not keys or not keys[0].text:
                        return False
                    assert keys[0].text == expected, "Synthetic SSH fingerprint differs from server key"
                    return True
                wait.until(ready)

            with SSHFixture(root/"ssh-server") as ssh:
                click("Capture repository");click("SSH remote")
                fill("SSH clone URL",ssh.url);fill("Snapshot name","synthetic-ssh-history")
                click("Private key file");fill("SSH private key",ssh.private_key)
                click("Inspect host key")
                wait_ssh_fingerprint(ssh.fingerprint)
                driver.find_element(By.CSS_SELECTOR,'input[aria-label="Confirm SSH host fingerprint"]').click()
                submit_modal();ssh_result=completed()
                assert ssh_result["jobs"][0]["result"]["url"]==ssh.url
                assert str(ssh.private_key) not in json.dumps(ssh_result)
                navigate("Repositories");fill("Search repository library","synthetic-ssh-history")
                wait.until(lambda d:len(d.find_elements(By.CSS_SELECTOR,".repository-card"))==1)
                click("Restore");fill("New bare repository",work/"ssh-restored.git");submit_modal();completed()
                assert inventory(ssh.repository)==inventory(work/"ssh-restored.git")
                encrypted_files(work)

                def submit_agent_capture(name, rotate_host=False):
                    click("Capture repository");click("SSH remote")
                    fill("SSH clone URL",ssh.url);fill("Snapshot name",name)
                    # Agent is the default. No private-key field/path is used.
                    assert not driver.find_elements(By.CSS_SELECTOR,'input[aria-label="SSH private key"]')
                    click("Inspect host key");wait_ssh_fingerprint(ssh.fingerprint)
                    driver.find_element(By.CSS_SELECTOR,'input[aria-label="Confirm SSH host fingerprint"]').click()
                    if rotate_host:
                        import paramiko
                        ssh.host_key=paramiko.RSAKey.generate(2048)
                    submit_modal()

                before_agent=status()["vault"]["itemCount"]
                submit_agent_capture("agent-ui-missing");completed("failed")
                assert status()["vault"]["itemCount"]==before_agent
                with agent.identity(ssh):
                    assert not ssh.private_key.exists()
                    submit_agent_capture("synthetic-agent-history");agent_result=completed()
                    assert agent_result["jobs"][0]["result"]["url"]==ssh.url
                    assert str(ssh.private_key) not in json.dumps(agent_result)
                    navigate("Repositories");fill("Search repository library","synthetic-agent-history")
                    wait.until(lambda d:len(d.find_elements(By.CSS_SELECTOR,".repository-card"))==1)
                    click("Restore");fill("New bare repository",work/"agent-ui-restored.git");submit_modal();completed()
                    assert inventory(ssh.repository)==inventory(work/"agent-ui-restored.git")
                    original_host=ssh.host_key;auth_before=len(ssh.auth_attempts)
                    before_agent=status()["vault"]["itemCount"]
                    try:
                        submit_agent_capture("agent-ui-changed-host",rotate_host=True)
                        completed("failed")
                        assert len(ssh.auth_attempts)==auth_before
                        assert status()["vault"]["itemCount"]==before_agent
                    finally:ssh.host_key=original_host
                    ssh.mode="stall";ssh.executing.clear()
                    submit_agent_capture("agent-ui-cancelled")
                    wait.until(lambda _:ssh.executing.is_set())
                    started=time.perf_counter();click("Cancel");completed("cancelled")
                    assert time.perf_counter()-started<2
                    assert status()["vault"]["itemCount"]==before_agent
                    assert not list(work.glob(".rs-git-*"))
                    ssh.mode="normal"
                submit_agent_capture("agent-ui-unloaded");completed("failed")
                assert status()["vault"]["itemCount"]==before_agent
                if os.name=="nt":
                    with agent.unavailable():
                        submit_agent_capture("agent-ui-service-stopped");completed("failed")
                        assert status()["vault"]["itemCount"]==before_agent
                encrypted_files(work)
                print("Native GUI agent capture/restore, changed-host-before-auth, unloaded identity, unavailable Windows service and cancellation passed.",flush=True)

                ssh.mode="stall";ssh.executing.clear();before_ssh=status()["vault"]["itemCount"]
                click("Capture repository");click("SSH remote")
                fill("SSH clone URL",ssh.url);fill("Snapshot name","cancelled-ssh")
                click("Private key file");fill("SSH private key",ssh.private_key);click("Inspect host key")
                wait_ssh_fingerprint(ssh.fingerprint)
                driver.find_element(By.CSS_SELECTOR,'input[aria-label="Confirm SSH host fingerprint"]').click()
                submit_modal();wait.until(lambda _:ssh.executing.is_set())
                started=time.perf_counter();click("Cancel");completed("cancelled")
                assert time.perf_counter()-started<2 and status()["vault"]["itemCount"]==before_ssh
                assert not list(work.glob(".rs-git-*"))

            # Real TLS discovery is read-only and imports only reviewed metadata.
            with DiscoveryFixture(root/"discovery-host") as host:
                host.provider="gitlab"
                navigate("Settings")
                fill("Connection label","Native discovery connection");select_value("Connection provider","gitlab");fill("Connection instance",host.instance)
                click("Save encrypted profile");profile=completed()["workflow"]["reference"]
                navigate("Transfers")
                summary=driver.find_element(By.CSS_SELECTOR,'.discovery-browser>summary');driver.execute_script("arguments[0].scrollIntoView({block:'center'});",summary);summary.click()
                select_value("Discovery connection",profile["id"]);fill("Discovery API token",TOKEN);fill("Discovery CA bundle",host.certificate)
                before=status()["vault"]["itemCount"]
                click("Read first page");result=completed()
                assert result["discovery"]["result"]["hasMore"] and result["vault"]["itemCount"]==before
                assert TOKEN not in json.dumps(result["discovery"])
                wait.until(lambda d:d.find_element(By.CSS_SELECTOR,'input[aria-label="Discovery API token"]').get_attribute("value")=="")
                try:
                    box=wait.until(lambda d:d.find_element(By.CSS_SELECTOR,'input[aria-label="Select repository group/sub/repo"]'))
                except TimeoutException:
                    debug=driver.execute_script("""return {connection:document.querySelector('select[aria-label="Discovery connection"]')?.value,open:document.querySelector('.discovery-browser')?.open,body:document.querySelector('.discovery-browser section')?.textContent.slice(0,1200)}""")
                    print("SYNTHETIC_DISCOVERY_DIAGNOSTICS="+json.dumps(debug),flush=True)
                    raise
                driver.execute_script("arguments[0].scrollIntoView({block:'center'});",box);box.click()
                fill("Discovered snapshot prefix","native-discovered");click("Add selected to refresh draft")
                fill("Queue label","Native discovered queue");click("Save encrypted queue");saved=completed()["workflow"]
                queued=saved["record"]["data"]["data"];assert len(queued["items"])==1 and queued["items"][0]["state"]=="pending" and queued["items"][0]["draft"]["profile"]==profile
                assert TOKEN not in json.dumps(saved) and all(method=="GET" for method,_ in host.api_requests)
                print("Native read-only discovery, API token isolation and reviewed durable draft import passed.",flush=True)

            # Fresh-source workflows use the same native encryption/capture
            # service and keep the original snapshots immutable.
            (source/"new-after-archive.txt").write_text("New source commit for refresh\n")
            git(source,"add",".");git(source,"commit","-m","newer source changes")
            navigate("Settings")
            fill("Connection label","Synthetic UI connection")
            select_value("Connection provider","gitlab")
            fill("Connection instance","https://git.example.invalid/platform")
            click("Save encrypted profile");profile_result=completed()
            profile_id=profile_result["workflow"]["reference"]["id"]
            assert profile_result["workflow"]["record"]["data"]["data"]["instance"]=="https://git.example.invalid/platform/"
            navigate("Transfers")
            wait.until(lambda d:d.find_elements(By.CSS_SELECTOR,f'select[aria-label="Saved connection"] option[value="{profile_id}"]'))
            # This picker resets to its placeholder after copying metadata.
            driver.execute_script("""
                const element=document.querySelector('select[aria-label="Saved connection"]');
                Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype,'value').set.call(element,arguments[0]);
                element.dispatchEvent(new Event('change',{bubbles:true}));
            """,profile_id)
            wait.until(lambda d:d.find_element(By.CSS_SELECTOR,'input[aria-label="Source clone URL"]').get_attribute("value")=="https://git.example.invalid/platform/")
            from selenium.webdriver.support.ui import Select
            for name in ("synthetic-bulk-first","synthetic-bulk-second"):
                select_value("Source connection","local")
                fill("Source folder",source);fill("New snapshot name",name)
                click("Add to refresh list")
                wait.until(lambda d:d.find_element(By.CSS_SELECTOR,'select[aria-label="Source connection"]').get_attribute("value")=="https")
                wait.until(lambda d:any(e.text==name for e in d.find_elements(By.CSS_SELECTOR,'.batch-row strong')))
            fill("Queue label","Synthetic durable bulk")
            click("Save encrypted queue");saved=completed()
            queue_id=saved["workflow"]["reference"]["id"]
            navigate("Overview");navigate("Transfers")
            def review_saved_queue(d):
                for row in d.find_elements(By.CSS_SELECTOR,'section[aria-label="Saved refresh queues"] .batch-row'):
                    if row.find_element(By.TAG_NAME,"strong").get_attribute("textContent")=="Synthetic durable bulk":
                        button=row.find_element(By.TAG_NAME,"button")
                        if not button.is_enabled():return False
                        d.execute_script("arguments[0].scrollIntoView({block:'center'});",button);button.click();return True
                return False
            wait.until(review_saved_queue)
            wait.until(lambda d:d.find_elements(By.CSS_SELECTOR,'input[aria-label="Confirm reviewed queue sources"]'))
            driver.find_element(By.CSS_SELECTOR,'input[aria-label="Confirm reviewed queue sources"]').click()
            click("Run reviewed captures")
            result=completed();assert result["workflow"]["record"]["data"]["data"]["state"]=="completed"
            assert result["workflow"]["reference"]["id"]==queue_id
            queue=result["workflow"]["record"]["data"]["data"]
            assert len(queue["items"])==2 and all(item["state"]=="captured" and item["snapshot"] for item in queue["items"])
            assert all(item["draft"]["profile"] is None for item in queue["items"]),"Local sources inherited a provider binding"
            assert TOKEN not in json.dumps(result["workflow"])
            wait.until(lambda d:len([e for e in d.find_elements(By.CSS_SELECTOR,'section[aria-label="Durable queue review"] .batch-row .badge') if e.get_attribute("textContent")=="captured"])==2)
            navigate("Repositories");fill("Search repository library","synthetic-bulk-first")
            try:
                def refreshed_card(d):
                    matches=d.find_elements(By.CSS_SELECTOR,'.repository-card h3[title="synthetic-bulk-first"]')
                    if not matches:return False
                    d.execute_script("arguments[0].scrollIntoView({block:'center'});",matches[0])
                    return True
                wait.until(refreshed_card)
            except TimeoutException:
                debug=driver.execute_async_script("""
                    const done=arguments[0];
                    window.__TAURI_INTERNALS__.invoke('get_items',{query:'synthetic-bulk-first',offset:0,limit:20,snapshotsOnly:true}).then(page=>done({
                        query:document.querySelector('input[aria-label="Search repository library"]')?.value,
                        cards:[...document.querySelectorAll('.repository-card h3')].map(e=>e.title),
                        messages:[...document.querySelectorAll('.library-panel .activity-empty,.library-panel .notice,.library-panel .empty-state h3')].map(e=>e.textContent.slice(0,200)),
                        snapshotNames:page.items.map(item=>item.name)
                    })).catch(()=>done({error:'Cannot read synthetic library'}));
                """)
                print("SYNTHETIC_LIBRARY_DIAGNOSTICS="+json.dumps(debug),flush=True)
                raise
            click("Restore");fill("New bare repository",work/"bulk-latest.git");click("Restore repository");completed()
            original_inventory=inventory(source);refreshed_inventory=inventory(work/"bulk-latest.git")
            assert original_inventory==refreshed_inventory,{"source":original_inventory,"restored":refreshed_inventory}
            with ProviderFixture(root/"fresh-compare-provider") as target:
                target.provider="gitlab";target.prefix="/platform"
                navigate("Migration plans")
                driver.find_element(By.CSS_SELECTOR,'input[aria-label="Capture current source before comparing"]').click()
                select_value("Source connection","local")
                fill("Source folder",source);fill("New snapshot name","synthetic-fresh-comparison")
                Select(driver.find_element(By.CSS_SELECTOR,'select[aria-label="Destination provider"]')).select_by_value("gitlab")
                driver.find_element(By.CSS_SELECTOR,'input[aria-label="Self-hosted instance"]').click()
                fill("Destination instance",target.instance);fill("Destination repository",target.project)
                fill("Destination access token",TOKEN);fill("Destination Git username",USERNAME);fill("Destination CA bundle",target.certificate)
                click("Prepare read-only plan")
                wait.until(lambda _:bool((status().get("plan") or {}).get("sourceName")=="synthetic-fresh-comparison"))
                observed=completed();assert observed["plan"]["rows"]>0
                assert all(method=="GET" or path.endswith("/git-upload-pack") for method,path in target.external_requests),target.external_requests
            with CreationFixture(root/"fresh-migration-provider") as target:
                navigate("New migrations")
                driver.find_element(By.CSS_SELECTOR,'input[aria-label="Refresh from source before preparing migration"]').click()
                select_value("Source connection","local")
                fill("Source folder",source);fill("New snapshot name","synthetic-before-migration")
                fill("New migration instance",target.instance);fill("New migration repository",target.project)
                fill("New migration token",TOKEN);fill("New migration username",USERNAME);fill("New migration CA",target.certificate)
                click("Prepare private migration")
                wait.until(lambda _:bool((status().get("newMigration") or {}).get("sourceName")=="synthetic-before-migration"))
                prepared=completed();assert prepared["newMigration"]["sourceName"]=="synthetic-before-migration"
                assert not target.exists,"Preparation created a remote repository"
            encrypted_files(work)

            click("Lock vault");wait.until(lambda _:status()["vault"] is None)
            assert status()["newMigration"] is None and status()["migrationResult"] is None and status()["migrationHistory"] is None
            # Legacy backup contains mixed authenticated payloads but no type
            # cache: misleading names must not assign Git/history actions.
            library_fixture=pathlib.Path(__file__).resolve().parents[1]/"tests/fixtures/record-library-v1.rsbackup"
            navigate("Backups");click("Restore backup")
            fill("Encrypted backup",library_fixture);fill("New vault location",root/"record-library-vault");fill("Original vault passphrase",password)
            click("Restore vault");completed()
            assert status()["vault"]["itemCount"]==4
            navigate("Repositories")
            wait.until(lambda d:len(d.find_elements(By.CSS_SELECTOR,".repository-card"))==4)
            assert not driver.find_elements(By.CSS_SELECTOR,".repository-card-actions button")
            navigate("New migrations");click("Browse saved snapshots")
            wait.until(lambda d:"0 Git snapshots" in d.find_element(By.CSS_SELECTOR,".snapshot-search-heading").text)
            assert not driver.find_elements(By.CSS_SELECTOR,".snapshot-option")
            click("Close");navigate("Repositories");click("Inspect record types");completed()
            git_name="migration-plan-"+"a"*32
            fill("Search repository library",git_name)
            wait.until(lambda d:len(d.find_elements(By.CSS_SELECTOR,".repository-card"))==1)
            wait.until(lambda d:d.find_element(By.CSS_SELECTOR,".repository-card .badge").text=="Git snapshot")
            click("Restore");fill("New bare repository",work/"record-library-empty.git");submit_modal();completed()
            refs,head,objects=inventory(work/"record-library-empty.git")
            assert not refs and not objects and head==b"symbolic:refs/heads/main\n"
            fill("Search repository library","");click("Table")
            wait.until(lambda d:len(d.find_elements(By.CSS_SELECTOR,".archive-panel tbody tr"))==4)
            assert sum(button.text.strip()=="Restore Git" for button in driver.find_elements(By.CSS_SELECTOR,".archive-panel button"))==1
            navigate("New migrations");click("Browse saved snapshots")
            wait.until(lambda d:len(d.find_elements(By.CSS_SELECTOR,".snapshot-option"))==1)
            assert git_name in driver.find_element(By.CSS_SELECTOR,".snapshot-option").text
            click("Lock vault");wait.until(lambda _:status()["vault"] is None)
            assert not driver.find_elements(By.CSS_SELECTOR,".snapshot-option")
            print("Native mixed-record recovery, explicit type inspection, misleading-name routing, filtered picker/table and Git restore passed.",flush=True)
            workflow_fixture=pathlib.Path(__file__).resolve().parents[1]/"tests/fixtures/workflows-v1.rsbackup"
            navigate("Backups");click("Restore backup")
            fill("Encrypted backup",workflow_fixture);fill("New vault location",root/"workflow-golden-vault");fill("Original vault passphrase","synthetic Git fixture passphrase")
            click("Restore vault");restored=completed();restore_job=restored["jobs"][0]["id"]
            navigate("Settings")
            wait.until(lambda d:any("Golden GitLab connection" in e.get_attribute("textContent") for e in d.find_elements(By.CSS_SELECTOR,'.connections-panel .batch-row')))
            navigate("Transfers");click("Review queue")
            wait.until(lambda d:d.find_elements(By.CSS_SELECTOR,'section[aria-label="Durable queue review"]'))
            text=driver.find_element(By.CSS_SELECTOR,'section[aria-label="Durable queue review"]').get_attribute("textContent")
            assert "interrupted" in text and "capture outcome unknown" in text,text
            assert not driver.find_elements(By.XPATH,"//button[normalize-space(.)='Run reviewed captures']")
            assert not status()["busy"] and status()["jobs"][0]["id"]==restore_job,"Recovery scheduled a capture"
            click("Requeue unfinished with new names")
            wait.until(lambda d:len(d.find_elements(By.CSS_SELECTOR,'.durable-refresh>section.panel:first-of-type .batch-row'))==2)
            assert status()["jobs"][0]["id"]==restore_job,"Drafting a retry scheduled work"
            click("Lock vault");wait.until(lambda _:status()["vault"] is None)
            assert "Golden GitLab connection" not in driver.find_element(By.TAG_NAME,"body").get_attribute("textContent")
            assert not driver.find_elements(By.CSS_SELECTOR,'section[aria-label="Durable queue review"]')
            print("Native encrypted connection profiles, durable captures, restored interrupted queues, explicit requeue and lock privacy passed.",flush=True)
            print("Native desktop encrypted archive, guarded personal GitHub/GitLab migrations, receipts, lock privacy and recovery passed.")
    finally:
        if driver:
            driver.quit()
        server.terminate()
        try:
            server.wait(timeout=10)
        except subprocess.TimeoutExpired:
            server.kill(); server.wait()


if __name__ == "__main__":
    main()
