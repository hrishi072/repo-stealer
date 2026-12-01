"""Install the actual desktop RPM and drive its native webview in an isolated distro."""
import argparse,pathlib,shutil,subprocess,tempfile,json
ROOT=pathlib.Path(__file__).resolve().parents[1]
parser=argparse.ArgumentParser();parser.add_argument('--distro',choices=['fedora','opensuse'],required=True);parser.add_argument('--rpm',type=pathlib.Path);parser.add_argument('--driver',type=pathlib.Path,required=True);args=parser.parse_args()
if args.rpm is None:
    packages=list((ROOT/'dist-desktop').glob('*.rpm'));assert len(packages)==1,'Expected one current desktop RPM';args.rpm=packages[0]
base='fedora:43' if args.distro=='fedora' else 'opensuse/leap:16.0'
# Test-only dependencies; runtime library dependencies must be resolved by the RPM.
install=('dnf install -y python3 python3-pip python3-virtualenv xorg-x11-server-Xvfb xorg-x11-xauth dbus-x11 shadow-utils webkitgtk6.0 && dnf clean packages' if args.distro=='fedora' else 'zypper --non-interactive modifyservice --disable openSUSE && zypper --non-interactive modifyrepo --enable openSUSE:repo-oss && sed -i \'s|http://cdn.opensuse.org|https://download.opensuse.org|g\' /etc/zypp/repos.d/*.repo && zypper --non-interactive --gpg-auto-import-keys refresh && zypper --non-interactive install python3 python3-pip python3-virtualenv xorg-x11-server-Xvfb xvfb-run xauth dbus-1-x11 dbus-1-daemon shadow webkit2gtk4-minibrowser ')
package=('dnf install -y --setopt=localpkg_gpgcheck=0 /packages/desktop.rpm' if args.distro=='fedora' else 'zypper --non-interactive --no-gpg-checks install /packages/desktop.rpm')
version=json.loads((ROOT/'apps/desktop/package.json').read_text())['version']
with tempfile.TemporaryDirectory(prefix='rs-rpm-image-') as temporary:
    context=pathlib.Path(temporary);shutil.copy2(args.rpm.resolve(),context/'desktop.rpm');shutil.copy2(args.driver.resolve(),context/'tauri-driver')
    # Both inputs are copied, rather than mounting the host workspace or Docker socket.
    shutil.copytree(ROOT/'scripts',context/'task/scripts',ignore=shutil.ignore_patterns('__pycache__'));(context/'task/apps/desktop').mkdir(parents=True);shutil.copy2(ROOT/'apps/desktop/package.json',context/'task/apps/desktop/package.json')
    (context/'Dockerfile').write_text(f'''FROM {base}
RUN {install}
COPY desktop.rpm /packages/desktop.rpm
RUN {package} && rpm -V repo-stealer-desktop && rpm -q --queryformat '%{{VERSION}}-%{{RELEASE}}\\n' repo-stealer-desktop
COPY tauri-driver /usr/local/bin/tauri-driver
RUN chmod 755 /usr/local/bin/tauri-driver && python3 -m venv /opt/test-tools && /opt/test-tools/bin/pip install selenium==4.52.0 paramiko==5.0.0 && useradd --create-home --uid 1000 rscheck
COPY task /task
USER rscheck
ENV PATH=/opt/test-tools/bin:/usr/local/bin:/usr/bin:/bin XDG_RUNTIME_DIR=/run/user/1000 GDK_BACKEND=x11 RS_EXPECT_UNIT_SCALE=1
WORKDIR /tmp
CMD {json.dumps(["/bin/sh","-c",'export RS_WEBKIT_DRIVER=$(find /usr -type f -name WebKitWebDriver 2>/dev/null | head -1); test -n "$RS_WEBKIT_DRIVER" && xvfb-run -a -s "-screen 0 1600x1200x24 -dpi 96" dbus-run-session -- python /task/scripts/test_desktop_native.py /usr/bin/repo-stealer-desktop --smoke'])}
''')
    tag=f'repo-stealer-rpm-test:{args.distro}'
    # BuildKit can retain FROM in its own cache without a Docker image tag.
    # Pull explicitly before inspecting the base digest.
    subprocess.run(['docker','pull',base],check=True,timeout=300)
    subprocess.run(['docker','build','--progress=plain','-t',tag,str(context)],check=True,timeout=1500)
    subprocess.run(['docker','image','inspect',base,'--format','{{json .RepoDigests}}'],check=True)
    subprocess.run(['docker','run','--rm','--shm-size=1g','--security-opt','seccomp=unconfined','--tmpfs','/run/user/1000:rw,mode=0700,uid=1000,gid=1000',tag],check=True,timeout=300)
print(f'Installed {args.distro} RPM {version}: native webview, readiness and encrypted backup roundtrip passed.')
