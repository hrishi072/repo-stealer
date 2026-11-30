"""Synthetic authenticated provider discovery. No live accounts or destination writes."""
import argparse,json,pathlib,tempfile,urllib.parse
from test_remote import HTTPSFixture,TOKEN
from test_workflows import apply,read
from test_git import app

class DiscoveryFixture(HTTPSFixture):
    def __init__(self,root):
        self.provider='github';self.prefix='/platform';self.mode='normal';self.api_requests=[]
        super().__init__(root)
    @property
    def instance(self):return self.url.removesuffix('/project.git')+self.prefix
    def handler(self):
        parent=super().handler();owner=self
        class Handler(parent):
            def process(self):
                owner.api_requests.append((self.command,self.path))
                parsed=urllib.parse.urlsplit(self.path);query=urllib.parse.parse_qs(parsed.query)
                api=owner.prefix+('/api/v3/' if owner.provider=='github' else '/api/v4/')
                assert self.command=='GET','Discovery attempted a mutation'
                if self.headers.get('Authorization')!='Bearer '+TOKEN:return self.send(401,TOKEN.encode())
                if owner.mode in ('denied','rate','redirect','invalid-json','oversized'):
                    if owner.mode=='denied':return self.send(403,TOKEN.encode())
                    if owner.mode=='rate':return self.send(429,TOKEN.encode(),{'Retry-After':'10'})
                    if owner.mode=='redirect':return self.send(302,headers={'Location':'https://external.invalid/steal-token'})
                    if owner.mode=='invalid-json':return self.send(200,b'invalid '+TOKEN.encode())
                    return self.send(200,b' '*(2*1024*1024+1))
                assert parsed.path==api+('user/repos' if owner.provider=='github' else 'projects'),self.path
                assert query['per_page']==['50']
                if owner.provider=='gitlab':assert query['membership']==['true'] and query['order_by']==['id']
                else:assert query['affiliation']==['owner,collaborator,organization_member']
                page=int(query['page'][0]);assert 1<=page<=100
                path='owner/repo' if owner.provider=='github' else 'group/sub/repo'
                row={'id':page,'archived':False,'disabled':False}
                clone=owner.instance+'/'+path+'.git'
                if owner.mode=='hostile-clone':clone='https://external.invalid/'+path+'.git'
                if owner.provider=='github':row.update(full_name=path,clone_url=clone,ssh_url='git@ssh.example.invalid:'+path+'.git')
                else:row.update(path_with_namespace=path,http_url_to_repo=clone,ssh_url_to_repo='git@ssh.example.invalid:'+path+'.git')
                rows=[row];headers={}
                if owner.mode=='duplicate':rows.append(row)
                if owner.mode=='full-unmarked':rows=[dict(row,id=i+1,**({'full_name':f'owner/repo-{i}','clone_url':owner.instance+f'/owner/repo-{i}.git','ssh_url':None} if owner.provider=='github' else {'path_with_namespace':f'group/repo-{i}','http_url_to_repo':owner.instance+f'/group/repo-{i}.git','ssh_url_to_repo':None})) for i in range(50)]
                if owner.mode=='empty':rows=[]
                if page==1 and owner.mode!='empty':
                    next_query=dict(query,page=['2']);target=owner.instance+('/api/v3/user/repos' if owner.provider=='github' else '/api/v4/projects')+'?'+urllib.parse.urlencode(next_query,doseq=True)
                    if owner.mode=='hostile-pagination':target='https://external.invalid/steal-token'
                    if owner.mode=='loop':target=target.replace('page=2','page=1')
                    if owner.mode!='full-unmarked':headers['Link']='<'+target+'>; rel="next"'
                    if owner.provider=='gitlab' and owner.mode!='full-unmarked':headers['X-Next-Page']='2'
                return self.send(200,json.dumps(rows).encode(),headers)
        return Handler

def main():
    parser=argparse.ArgumentParser();parser.add_argument('binary',type=pathlib.Path);args=parser.parse_args();binary=args.binary.resolve()
    with tempfile.TemporaryDirectory(prefix='rs-discovery-test-') as temporary:
        root=pathlib.Path(temporary);vault=root/'vault';app(binary,'vault','init',vault)
        with DiscoveryFixture(root/'host') as host:
            for provider in ('github','gitlab'):
                host.provider=provider;host.mode='normal'
                profile=apply(binary,vault,{'kind':'save_profile','id':None,'expectedRevision':None,'label':provider+' discovery','provider':provider,'instance':host.instance})
                request={'kind':'discover','profile':profile['reference'],'page':1,'token':TOKEN,'caFile':str(host.certificate)}
                before=app(binary,'vault','list',vault).stdout
                first=apply(binary,vault,request);page=first['result'];assert page['hasMore'] and not page['reachedEnd'] and len(page['repositories'])==1 and page['repositories'][0]['id']=='1',first
                assert TOKEN not in json.dumps(first)
                second=apply(binary,vault,dict(request,page=2));assert second['result']['reachedEnd'] and not second['result']['hasMore']
                for mode,code in [('denied','access_denied'),('rate','rate_limited'),('redirect','redirect_refused'),('invalid-json','invalid_json'),('oversized','api_body_exceeds_limit'),('hostile-clone','invalid_discovery_page'),('duplicate','invalid_discovery_page'),('hostile-pagination','pagination_unverified'),('loop','pagination_unverified'),('full-unmarked','pagination_unverified')]:
                    host.mode=mode;result=apply(binary,vault,request,ok=False);data=json.loads(result.stdout);assert data['result']['issue']['code']==code,(mode,data);assert not data['result']['reachedEnd'] and not data['result']['hasMore'];assert TOKEN not in result.stdout.decode() and TOKEN not in result.stderr.decode()
                host.mode='empty';empty=apply(binary,vault,request);assert empty['result']['reachedEnd'] and not empty['result']['repositories']
                count=len(host.api_requests);apply(binary,vault,dict(request,page=101),ok=False);assert len(host.api_requests)==count
                apply(binary,vault,{'kind':'save_profile','id':profile['reference']['id'],'expectedRevision':0,'label':'Changed discovery','provider':provider,'instance':host.instance})
                count=len(host.api_requests);apply(binary,vault,request,ok=False);assert len(host.api_requests)==count
                assert before.count(b'connection-profile-')+1==app(binary,'vault','list',vault).stdout.count(b'connection-profile-')
                assert not read(binary,vault,'list')['queues'],'Discovery scheduled a queue'
            assert all(method=='GET' for method,_ in host.api_requests)
        print('Read-only provider discovery, prefixed instances, bounded pagination, hostile links/identities, stale profiles and credential isolation passed.')
if __name__=='__main__':main()
