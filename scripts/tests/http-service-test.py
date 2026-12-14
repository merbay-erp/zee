#!/usr/bin/env python3
"""K283 preparation: real owned process cleanup; HTTP/PG/user-unit acceptance separate."""
import contextlib,hashlib,importlib.util,io,json,os,runpy,signal,socket,sys,tempfile,time,unittest
from pathlib import Path
from unittest import mock
ROOT=Path(__file__).resolve().parents[1];spec=importlib.util.spec_from_file_location('http_service',ROOT/'http-service.py');M=importlib.util.module_from_spec(spec);spec.loader.exec_module(M)
A=runpy.run_path(str(ROOT/'db-hazirlik.py'));G=A['main'].__globals__

class Cases(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name).resolve();self.root.chmod(0o700)
        self.project=self.root/'worker';self.project.mkdir(mode=0o700);(self.project/'.zee').mkdir(mode=0o700)
        self.probe=self.root/'probe';self.probe.mkdir(mode=0o700)
        for p in (self.project,self.probe):
            (p/'ana.dil').write_text('"anonymous" yaz\n');(p/'proje.dil').write_text('proje "anonymous" olsun\n')
        self.contract=self.root/'contract.json';self.contract.write_text('{}')
        self.credentials=self.root/'credentials';self.credentials.mkdir(mode=0o700);(self.credentials/'db').write_text('synthetic');(self.credentials/'db').chmod(0o600)
        self.ca=self.root/'ca.pem';self.ca.write_text('public fixture CA');self.ca.chmod(0o600)
        self.repo=self.root/'repo';self.repo.mkdir();self.file=self.root/'config.json'
        # K-369: both probe sockets stay bound until both ports are read; a
        # released ephemeral port may be handed out again (CI 'service refused').
        with socket.socket() as first,socket.socket() as second:
            first.bind(('127.0.0.1',0));second.bind(('127.0.0.1',0));ports=[first.getsockname()[1],second.getsockname()[1]]
        binary=Path(sys.executable).resolve()
        self.value={'schema':'zee-http-service-1','repo':str(self.repo),'source_sha':'1'*40,'dil':str(binary),'binary_sha256':self.sha(binary),'project':str(self.project),'project_files':{x.name:self.sha(x)for x in self.project.iterdir()if x.is_file()},'probe_project':str(self.probe),'probe_files':{x.name:self.sha(x)for x in self.probe.iterdir()},'contract':str(self.contract),'contract_sha256':self.sha(self.contract),'application_revision':'2'*40,'origin':'https://fixture.example','worker_ports':ports,'readiness_file':str(self.project/'.zee/ready.json'),'health_path':'/health','health_body':'ok','state':str(self.root/'state'),'watch_interval':2,'probe_deadline':1,'readiness_ttl':6,'credential_root':None,'credential_env':[],'probe_credential_root':str(self.credentials),'probe_credential_name':'db','probe_ca':str(self.ca),'probe_ca_sha256':self.sha(self.ca)}
        self.write();M.T.D.CANCELLED=False
    def tearDown(self):M.T.D.CANCELLED=False;self.temp.cleanup()
    def sha(self,p):return hashlib.sha256(p.read_bytes()).hexdigest()
    def write(self):self.file.write_text(json.dumps(self.value));self.file.chmod(0o600)
    def config(self):return M.configuration(self.file)
    def test_default_check_has_no_child_or_state(self):
        with mock.patch.object(M,'pins'),mock.patch.object(M,'execute',side_effect=AssertionError('must not execute')):self.assertEqual(M.main(['--config',str(self.file)]),0)
        self.assertFalse((self.root/'state').exists())
    def test_strict_paths_source_inventory_and_ttl_budget(self):
        for field,value in [('readiness_ttl',2),('worker_ports',[10,10]),('project_files',{'../foreign':'0'*64}),('credential_env',['PRIVATE=secret'])]:
            old=self.value[field];self.value[field]=value;self.write()
            with self.assertRaises((ValueError,M.W.Reject)):self.config()
            self.value[field]=old
    def test_source_or_contract_drift_refuses_before_spawn(self):
        c=self.config();self.contract.write_text('changed')
        with mock.patch.object(M.T.D,'clean_exact'),self.assertRaises(ValueError):M.pins(c)
    def test_render_is_simple_not_notify_and_has_reload_and_cgroup_budget(self):
        M.render(self.file,self.root/'units');unit=(self.root/'units/zee-http.service').read_text()
        for text in ('Type=simple','ExecReload=/bin/kill -HUP $MAINPID','KillMode=mixed','TimeoutStopSec=210','NoNewPrivileges=yes'):self.assertIn(text,unit)
        self.assertNotIn('WantedBy',unit)
    def test_actual_watcher_death_cleans_all_owned_workers_foreign_survives(self):
        c=self.config();children=[];original=M.W.Supervisor.spawn
        # K-319: yavaş CI'da test 30 sn'yi aşınca yabancı süreç kendiliğinden bitip 'öldürüldü' sanılıyordu; finally temizler.
        foreign=M.T.D.subprocess.Popen([sys.executable,'-c','import time;time.sleep(600)'],start_new_session=True)
        def spawn(owner,*args,**kw):child=original(owner,*args,**kw);children.append(child);return child
        def run(owner):
            workers=[owner.spawn([sys.executable,'-c','import time;time.sleep(30)'])for _ in range(2)]
            owner.live(workers);os.kill(owner.watcher.pid,signal.SIGTERM)
            deadline=time.monotonic()+2
            while owner.exit_status(owner.watcher)is None:
                self.assertLess(time.monotonic(),deadline);time.sleep(.01)
            owner.live(workers)
        try:
            with mock.patch.object(M,'pins',return_value={}),mock.patch.object(M,'watcher_argv',return_value=[sys.executable,'-c','import time;time.sleep(30)']),mock.patch.object(M.W.Supervisor,'spawn',spawn),mock.patch.object(M.W.Supervisor,'run',run),self.assertRaises(M.W.Reject):M.execute(c)
            self.assertEqual(len(children),3);self.assertTrue(all(p.returncode is not None for p in children));self.assertIsNone(M.T.D.held_status(foreign))
        finally:M.T.D.stop_owned(foreign,grace=.2)
    def test_signal_during_setup_does_not_launch_worker(self):
        def cancelled(c):os.kill(os.getpid(),signal.SIGTERM)
        with mock.patch.object(M,'pins',side_effect=cancelled),mock.patch.object(M,'execute',side_effect=AssertionError('no child')),self.assertRaises(ValueError):M.main(['--config',str(self.file),'--run'])
    def test_cleanup_failure_cannot_publish_success(self):
        c=self.config();previous=signal.getsignal(signal.SIGTERM)
        with mock.patch.object(M,'pins',return_value={}),mock.patch.object(M.Service,'run'),mock.patch.object(M.Service,'cleanup',side_effect=OSError('injected')),self.assertRaises(OSError):M.execute(c)
        self.assertEqual(signal.getsignal(signal.SIGTERM),previous)
        self.assertFalse((self.root/'state/last.json').exists())
    def test_probe_environment_no_ambient_secret_forwarding(self):
        c=self.config()
        with mock.patch.dict(os.environ,{'K283_AMBIENT_PRIVATE_CANARY':'must-not-forward'}):
            env=M.watcher_environment(c)
        self.assertNotIn('K283_AMBIENT_PRIVATE_CANARY',env)
        self.assertEqual(set(env),{'PATH','LANG','LC_ALL','TZ','ZEE_READINESS_DATABASE_URL','ZEE_READINESS_DATABASE_URL_TLS_CA_PEM'})
        with mock.patch.dict(os.environ,{'ZEE_READINESS_DATABASE_URL':'forbidden'}),self.assertRaises(Exception):M.watcher_environment(c)
    def test_query_budget_restored_after_identity_failure(self):
        c=self.config()
        with M.T.locked(c['state'])as anchor:
            service=M.Service(c,anchor,M.W.JsonLog())
            def query(owner,*args):
                self.assertEqual(owner.a.stop_grace,1);raise ValueError('modeled failed identity')
            with mock.patch.object(M.W.Supervisor,'query_json',query),self.assertRaises(ValueError):service.query_json('--json')
            self.assertEqual(service.a.stop_grace,55)
    def test_native_driver_unsupported_preflight_has_no_output_or_commands(self):
        support=runpy.run_path(str(ROOT/'tests/service-native-support.py'));args=type('Args',(),{'sha':'1'*40,'binary_sha256':'2'*64})()
        with mock.patch.object(support['sys'],'platform','unsupported'),mock.patch.object(support['D'].T.D,'run',side_effect=AssertionError('no command')),self.assertRaises(ValueError):support['Campaign'](args,'test')
    def test_native_driver_replaced_link_is_not_deleted(self):
        support=runpy.run_path(str(ROOT/'tests/service-native-support.py'));campaign=support['Campaign'].__new__(support['Campaign']);campaign.stopped=False;campaign.deadline=time.monotonic()+5
        target=self.root/'unit';target.write_text('owned');foreign=self.root/'foreign';foreign.write_text('foreign');link=self.root/'link';link.symlink_to(target);st=link.lstat()
        campaign.units={'zee-http.service':True};campaign.links=[{'path':link,'target':target,'identity':(st.st_dev,st.st_ino),'sha256':self.sha(target)}]
        link.unlink();link.symlink_to(foreign)
        with mock.patch.object(campaign,'stop'),self.assertRaises(ValueError):campaign.unlink()
        self.assertTrue(link.is_symlink());self.assertEqual(foreign.read_text(),'foreign')
    def test_cgroup_scan_caps_all_entries_before_eager_allocation(self):
        support=runpy.run_path(str(ROOT/'tests/service-native-support.py'));campaign=support['Campaign'].__new__(support['Campaign']);campaign.stopped=False;campaign.deadline=time.monotonic()+5
        base=self.root/'cgroup';group=base/'user.slice/owned';group.mkdir(parents=True)
        for n in range(257):(group/str(n)).write_text('')
        realpath=Path
        def path(value):return base if value=='/sys/fs/cgroup' else realpath(value)
        with mock.patch.object(campaign,'system',return_value=b'/user.slice/owned'),mock.patch.dict(campaign.empty.__globals__,Path=path),self.assertRaises(ValueError):campaign.empty('zee-http.service')
    def test_native_driver_cleanup_failure_requires_nonzero_campaign(self):
        support=runpy.run_path(str(ROOT/'tests/service-native-support.py'));campaign=support['Campaign'].__new__(support['Campaign']);campaign.proof={'status':'failed'}
        with mock.patch.object(campaign,'close'),self.assertRaises(ValueError):campaign.__exit__(None,None,None)
    def test_explicit_development_optin_never_allows_dirty_build(self):
        for flag in (False,True):
            self.value['allow_development']=flag;self.write();c=self.config();self.assertEqual(M.worker_arguments(c).pilot,flag)
            with M.T.locked(c['state'])as anchor:
                service=M.Service(c,anchor,M.W.JsonLog())
                with mock.patch.object(M.W.Supervisor,'query_json',return_value={'dirty':True,'source_sha':c['source_sha']}),self.assertRaises(ValueError):service.query_json('--json')
                with mock.patch.object(M.W.Supervisor,'query_json',return_value={'dirty':False,'source_sha':c['source_sha']}):self.assertFalse(service.query_json('--json')['dirty'])
        del self.value['allow_development'];self.write();self.assertFalse(self.config()['allow_development'])
    def test_quiet_invalid_cli_subprocess(self):
        r=M.T.D.subprocess.run([sys.executable,'-I','-B',str(ROOT/'http-service.py'),'--PRIVATE_CANARY'],capture_output=True,timeout=5)
        self.assertEqual(r.returncode,2);self.assertEqual(r.stdout+r.stderr,b'')
    def watch(self,probe,extra=()):
        calls=[]
        class Gate:
            def __init__(self,*a):pass
            def write(self,value):calls.append(value)
            def close(self):calls.append('closed')
        argv=['--dil','/bin/true','--project','/tmp','--worker-project','/tmp','--gate','/tmp/ready.json','--expected-source','1'*40,'--application-revision','2'*40,'--contract','/tmp/contract.json','--contract-sha256','3'*64,'--continuous',*extra]
        out=io.StringIO()
        with mock.patch.dict(G,Gate=Gate,canonical_directory=lambda p:Path(p),probe=probe),contextlib.redirect_stdout(out):code=A['main'](argv)
        return code,json.loads(out.getvalue()),calls
    def test_continuous_actual_term_final_false_restores_handler(self):
        old=signal.getsignal(signal.SIGTERM)
        def probe(a,g,c):g.write(True);os.kill(os.getpid(),signal.SIGTERM)
        code,result,calls=self.watch(probe)
        self.assertEqual(code,2);self.assertEqual(result['reason'],'cancelled');self.assertEqual(calls,[False,True,False,'closed']);self.assertEqual(signal.getsignal(signal.SIGTERM),old)
    def test_continuous_rejects_combined_finite_round_count(self):
        code,result,calls=self.watch(lambda *a:self.fail(),('--rounds','2'));self.assertEqual(code,2);self.assertEqual(calls,[])
    def test_continuous_migration_failure_retries_then_term(self):
        counter=[]
        def probe(a,g,c):
            counter.append(1)
            if len(counter)==1:raise A['Reject']('migration')
            g.write(True);os.kill(os.getpid(),signal.SIGTERM)
        with mock.patch.object(G['time'],'monotonic',side_effect=range(0,100,3)),mock.patch.object(G['time'],'sleep'):
            code,result,calls=self.watch(probe)
        self.assertEqual(code,2);self.assertEqual(calls,[False,False,True,False,'closed'])

class RestartCases(unittest.TestCase):
    def setUp(self):
        native=runpy.run_path(str(ROOT/'tests/http-service-native.py'))
        self.fail_owned=native['fail_owned_http']
        self.evidence=native['restart_evidence']
        campaign=native['Campaign']
        self.c=campaign.__new__(campaign)
        self.c.stopped=False
        self.c.deadline=time.monotonic()+5
        self.c.units={'zee-http.service':True}
        self.c.system=mock.Mock(side_effect=self.system)
        self.c.wait=lambda check,budget:self.c.need(check())
        self.version=b'255.4-1ubuntu8.18'
        self.after_id='b'*32
        self.count=1
        self.mode='mixed'
        self.final_kill='yes'
        self.group='/user.slice/owned/zee-http.service'
        temp=tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        base=Path(temp.name)
        self.events=base/self.group.lstrip('/')/'cgroup.events'
        self.events.parent.mkdir(parents=True)
        self.events.write_bytes(b'populated 1\n')
        self.after=b'populated 0\n'
        def path(value):return base if value=='/sys/fs/cgroup' else Path(value)
        for method in (self.fail_owned,self.c.empty):
            patcher=mock.patch.dict(method.__globals__,Path=path)
            patcher.start();self.addCleanup(patcher.stop)
    def system(self,label,*args):
        if label=='manager-version':return self.version
        if label in ('before-restart','after-restart'):
            ident,count=('a'*32,0) if label=='before-restart' else (self.after_id,self.count)
            return (f'InvocationID={ident}\nNRestarts={count}\nControlGroup={self.group}\n'
                    f'KillMode={self.mode}\nSendSIGKILL={self.final_kill}\nActiveState=active\n').encode()
        if label=='kill-owned-http':
            self.events.write_bytes(self.after)
            return b''
        if label=='cgroup-zee-http.service':return self.group.encode()
        self.fail(label)
    def test_255_fails_main_then_checks_drained_group_and_one_restart(self):
        _,before=self.fail_owned(self.c)
        self.c.system.assert_any_call('kill-owned-http','kill','--kill-whom=main','--signal=SIGKILL','zee-http.service')
        self.assertEqual(self.evidence(self.c,before),dict(invocation_changed=True,restarts_before=0,
                         restarts_after=1,previous_cgroup_drained=True))
    def test_other_managers_keep_all_process_signal(self):
        for version in (b'254',b'256.1',b'2550.1'):
            self.version=version
            self.c.system.reset_mock()
            _,before=self.fail_owned(self.c)
            self.assertIsNone(before)
            self.c.system.assert_called_with('kill-owned-http','kill','--kill-who=all','--signal=SIGKILL','zee-http.service')
            self.assertEqual(self.evidence(self.c,before),{})
    def test_unchanged_invocation_rejected(self):
        _,before=self.fail_owned(self.c)
        self.after_id='a'*32
        with self.assertRaises(ValueError):self.evidence(self.c,before)
    def test_stalled_or_skipped_restart_counter_rejected(self):
        _,before=self.fail_owned(self.c)
        for self.count in (0,2):
            with self.assertRaises(ValueError):self.evidence(self.c,before)
    def test_populated_cgroup_rejected(self):
        self.after=b'populated 1\n'
        with self.assertRaises(ValueError):self.fail_owned(self.c)
    def test_without_mixed_mode_or_final_kill_never_signals(self):
        for self.mode,self.final_kill in (('process','yes'),('mixed','no')):
            self.c.system.reset_mock()
            with self.assertRaises(ValueError):self.fail_owned(self.c)
            self.assertNotIn('kill-owned-http',[call.args[0] for call in self.c.system.call_args_list])
    def test_new_group_or_invalid_invocation_rejected(self):
        _,before=self.fail_owned(self.c)
        self.after_id='0'*32
        with self.assertRaises(ValueError):self.evidence(self.c,before)
        self.after_id='b'*32
        self.group='/user.slice/other/zee-http.service'
        with self.assertRaises(ValueError):self.evidence(self.c,before)
    def test_missing_or_ambiguous_population_rejected(self):
        for self.after in (b'',b'populated 0\npopulated 1\n',b'populated 2\n'):
            self.events.write_bytes(b'populated 1\n')
            with self.assertRaises(ValueError):self.fail_owned(self.c)
    def test_unowned_unit_never_signalled(self):
        self.c.units.clear()
        with self.assertRaises(ValueError):self.fail_owned(self.c)
        self.c.system.assert_not_called()

if __name__=='__main__':unittest.main()
