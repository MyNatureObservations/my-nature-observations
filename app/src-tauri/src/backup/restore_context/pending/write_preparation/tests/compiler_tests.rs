use super::*;

// Compile actual production owners/factories; stub only I/O and adjacent backends.
// Positive controls must compile before expected diagnostic checks.
fn declaration(source: &str, prefix: &str) -> String {
    let start = source.find(prefix).unwrap();
    let mut depth = 0;
    for (offset, ch) in source[start..].char_indices() {
        if ch == '{' {
            depth += 1;
        }
        if ch == '}' {
            depth -= 1;
            if depth == 0 {
                return source[start..start + offset + 1].to_owned();
            }
        }
    }
    panic!("unterminated declaration")
}
fn signature(source: &str, prefix: &str) -> String {
    let start = source.find(prefix).unwrap();
    let end = source[start..].find('{').unwrap() + start;
    format!("{} {{ unimplemented!() }}", &source[start..end])
}
#[test]
fn write_preparation_compiler_checks_actual_factories_and_session_ownership() {
    let context_source = include_str!("../../../../restore_context.rs");
    let pending_source = include_str!("../../../pending.rs");
    let production_source = include_str!("../../write_preparation.rs");
    let mut production = production_source
        .split("#[cfg(all(test, target_os = \"macos\"))]")
        .next()
        .unwrap()
        .to_owned();
    for name in ["fn verify(", "fn retained_name_matches("] {
        let body = declaration(&production, name);
        production = production.replace(&body, &signature(&body, name));
    }
    let dir = tempfile::TempDir::new().unwrap();
    let projected = dir.path().join("write_preparation.rs");
    let active_source = include_str!("../../write_preparation/active_close.rs");
    let mut active = active_source
        .split("#[cfg(all(test, target_os = \"macos\"))]")
        .next()
        .unwrap()
        .to_owned();
    for name in [
        "fn check_before(",
        "fn check_after(",
        "fn check_common_after(",
        "fn check_abc_connections_closed(",
    ] {
        let body = declaration(&active, name);
        active = active.replace(&body, &signature(&body, name));
    }
    let body = declaration(&active, "pub(crate) fn check_before_writer(");
    active = active.replace(
        &body,
        &signature(&body, "pub(crate) fn check_before_writer("),
    );
    // Runtime close/handoff is exercised with real resources by subprocesses.
    // Keep its ACTUAL consuming signature here, just as the I/O checks above;
    // adjacent resource stubs must not pretend to implement SQLite close.
    let body = declaration(&active, "fn close_b(");
    active = active.replace(&body, &signature(&body, "fn close_b("));
    let body = declaration(&active, "fn close_c(");
    active = active.replace(&body, &signature(&body, "fn close_c("));
    active.push_str("\npub(crate) fn close_c_for_probe<'m,'s>(p:PreparedWriteEpisode<'m,'s>)->std::result::Result<PreparedWriteEpisode<'m,'s>,Box<ActiveCloseFailure<'m,'s>>>{p.close_c()}\n");
    active.push_str("\npub(crate) fn close_b_for_probe<'m,'s>(p:PreparedWriteEpisode<'m,'s>)->std::result::Result<PreparedWriteEpisode<'m,'s>,Box<ActiveCloseFailure<'m,'s>>>{p.close_b()}\n");
    active = active.replace("mod preflight;", "").replace(
        "#[cfg(all(target_os = \"macos\", any(test, panic = \"abort\")))]\nmod writer;",
        "",
    );
    // Adjacent backend type paths only; actual enum and ownership code remain.
    active = active
        .replace("crate::backup::restore::", "crate::owner::")
        .replace("crate::backup::pre_restore::", "crate::owner::");
    let active_path = dir.path().join("active_close.rs");
    fs::write(&active_path, active).unwrap();
    production.push_str(&format!(
        "\n#[path={active_path:?}] pub(crate) mod active_close;\n"
    ));
    fs::write(&projected, production).unwrap();
    let context = declaration(context_source, "pub(crate) struct RestoreContext");
    let policy = format!(
        "{} {} {}",
        declaration(context_source, "struct TerminalPolicy"),
        declaration(context_source, "enum TerminalPhase"),
        declaration(context_source, "impl TerminalPolicy")
    );
    let authorization = declaration(context_source, "pub(crate) struct AuthorizedRestore");
    let marker = declaration(pending_source, "pub(crate) struct PendingMarker");
    let publish = signature(pending_source, "fn publish_with<");
    let outer = signature(context_source, "pub(crate) fn with_restore_context<");
    let inner = signature(context_source, "fn with_active<");
    let common = format!(
        r#"
extern crate uuid;
mod database_state {{ pub mod recovery_session {{
    pub struct RecoverySession<'m,'s>(std::marker::PhantomData<&'m crate::owner::Maintenance<'s>>);
    pub struct ContextSessionBinding<'m,'s>(std::marker::PhantomData<&'m crate::owner::Maintenance<'s>>);
    impl RecoverySession<'_, '_> {{
        pub fn session_id(&self)->uuid::Uuid{{unimplemented!()}}
        pub fn bind_context<'m,'s>(&self,_:&'m crate::owner::Maintenance<'s>)->Result<ContextSessionBinding<'m,'s>,String>{{unimplemented!()}}
        pub fn directory_identity(&self)->Result<(u64,u64),String>{{unimplemented!()}}
    }}
    impl ContextSessionBinding<'_, '_> {{
        pub fn check_session(&self,_:&RecoverySession<'_, '_>)->Result<(),String>{{unimplemented!()}}
        pub fn database_path(&self)->&std::path::Path{{unimplemented!()}}
        pub fn operation_id(&self)->uuid::Uuid{{unimplemented!()}}
    }}
}} }}
mod owner {{
    use std::{{fs::File, path::{{Path, PathBuf}}, io, sync::{{Arc, atomic::AtomicBool}}}};
    pub struct DatabaseState;
    pub struct Maintenance<'s>(pub &'s DatabaseState);
    impl Maintenance<'_>{{pub fn operation_id(&self)->uuid::Uuid{{unimplemented!()}}}}
    pub struct ActiveFiles;
    pub struct ActiveDatabase;
    impl ActiveDatabase {{ pub fn close_inner(&mut self)->rusqlite::Result<ActiveFiles>{{unimplemented!()}} pub fn path(&self)->&Path{{unimplemented!()}}}}
    pub struct PreparedRestore;
    pub struct PreparedCloseFailure;
    pub struct ClosedPreparedRestore;
    pub struct ProtectionRecord<'m,'s>(std::marker::PhantomData<&'m Maintenance<'s>>);
    pub struct VerifiedProtection<'m,'s>(std::marker::PhantomData<&'m Maintenance<'s>>);
    #[derive(Debug)] pub struct ContextError;
    type Result<T> = std::result::Result<T,ContextError>;
    #[derive(Debug)] enum MarkerError {{Binding}}
    type MarkerResult<T> = std::result::Result<T,MarkerError>;
    #[derive(PartialEq)] struct Identity;
    impl Identity{{fn from_parts(_:u64,_:u64)->Self{{Self}}}}
    #[derive(Debug, Clone, Copy, PartialEq, Eq)] enum Point {{ FileSync, Published, DirectorySync, FinalSync }}
    {policy}
    {context}
    {authorization}
    {marker}
    impl<'m,'s> RestoreContext<'m,'s> {{
        pub fn authorize(&mut self)->Result<AuthorizedRestore<'_,'m,'s>> {{ unimplemented!() }}
    }}
    {publish}
    pub mod tauri {{ pub struct AppHandle; }}
    {outer}
    {inner}
    #[path={projected:?}] pub mod write_preparation;
}}
use owner::{{RestoreContext,PreparedRestore}};
use owner::write_preparation::{{PendingWrite,DurableWritePreparation}};
use owner::write_preparation::active_close::{{WriteInputs,WriteEpochInputs,EpochVerificationView,PreparedWriteEpisode}};
use database_state::recovery_session::RecoverySession;
fn consume<'m,'s>(c:RestoreContext<'m,'s>,s:RecoverySession<'m,'s>)->PendingWrite<'m,'s>{{
    c.publish_write_preparation().unwrap().prepare_write(s).unwrap()
}}
fn context_for_probe<'m,'s>(_:&'m owner::Maintenance<'s>)->RestoreContext<'m,'s>{{unimplemented!()}}
fn session_for_probe<'m,'s>()->RecoverySession<'m,'s>{{unimplemented!()}}
"#
    );
    let compiler = crate::compiler_probe::CompilerProbe::new(dir.path(), true);
    let compile = |probe: &str| compiler.compile(&common, probe);
    let positive = compile(
        r#"
fn c_close_valid<'m,'s>(p:PreparedWriteEpisode<'m,'s>)->PreparedWriteEpisode<'m,'s>{owner::write_preparation::active_close::close_c_for_probe(p).unwrap()}
fn b_close_valid<'m,'s>(p:PreparedWriteEpisode<'m,'s>)->PreparedWriteEpisode<'m,'s>{owner::write_preparation::active_close::close_b_for_probe(p).unwrap()}
fn episode_valid<'m,'s>(p:WriteEpochInputs<'m,'s>)->PreparedWriteEpisode<'m,'s>{p.prepare_episode().unwrap()}
fn view_valid(p:&WriteEpochInputs<'_,'_>){p.with_verification(|v|{let _=(v.generation(),v.session_id(),v.operation_id(),v.pending_bytes().len());});}
fn epoch_valid<'m,'s>(p:WriteInputs<'m,'s>)->WriteEpochInputs<'m,'s>{p.into_epoch_inputs()}
fn close_valid<'m,'s>(p:PendingWrite<'m,'s>)->WriteInputs<'m,'s>{p.close_active().unwrap()}
fn valid<'m,'s>(c:RestoreContext<'m,'s>,s:RecoverySession<'m,'s>)->PendingWrite<'m,'s>{consume(c,s)}
fn scoped(app:&owner::tauri::AppHandle,c:PreparedRestore){
    owner::with_restore_context(app,c,std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),|c|{drop(consume(c,session_for_probe()));Ok(())}).unwrap();
}
"#,
    );
    positive.assert_success();
    for (name, probe, reason, operation) in [
        (
            "C close private",
            "fn bad(p:PreparedWriteEpisode<'_ ,'_>){let _=p.close_c();}",
            "E0624",
            "p.close_c()",
        ),
        (
            "C close once",
            "fn bad(p:PreparedWriteEpisode<'_ ,'_>){let _=owner::write_preparation::active_close::close_c_for_probe(p);drop(p);}",
            "E0382",
            "drop(p)",
        ),
        (
            "C close no ready",
            "fn bad(p:PreparedWriteEpisode<'_ ,'_>){let p=owner::write_preparation::active_close::close_c_for_probe(p).unwrap();p.into_ready();}",
            "E0599",
            "p.into_ready()",
        ),
        (
            "C close no completion",
            "fn bad(p:PreparedWriteEpisode<'_ ,'_>){let p=owner::write_preparation::active_close::close_c_for_probe(p).unwrap();p.completion_proof();}",
            "E0599",
            "p.completion_proof()",
        ),
        (
            "B close creates no Ready authority",
            "fn bad(p:PreparedWriteEpisode<'_,'_>){let p=owner::write_preparation::active_close::close_b_for_probe(p).unwrap();let _=p.into_ready();}",
            "E0599",
            "p.into_ready()",
        ),
        (
            "B close creates no CompletionProof",
            "fn bad(p:PreparedWriteEpisode<'_,'_>){let p=owner::write_preparation::active_close::close_b_for_probe(p).unwrap();let _=p.completion_proof();}",
            "E0599",
            "p.completion_proof()",
        ),
        (
            "B close consumes episode exactly once",
            "fn bad(p:PreparedWriteEpisode<'_,'_>){let _=owner::write_preparation::active_close::close_b_for_probe(p);drop(p);}",
            "E0382",
            "drop(p)",
        ),
        (
            "B close stays private",
            "fn bad(p:PreparedWriteEpisode<'_,'_>){let _=p.close_b();}",
            "E0624",
            "p.close_b()",
        ),
        (
            "move real borrowed Maintenance shape",
            "fn bad<'s>(m:owner::Maintenance<'s>){let c=context_for_probe(&m);let p=consume(c,session_for_probe()).close_active().unwrap().into_epoch_inputs().prepare_episode().unwrap();drop(m);drop(p);}",
            "E0505",
            "drop(m)",
        ),
        (
            "mutable Maintenance before borrowed chain ends",
            "fn bad<'s>(mut m:owner::Maintenance<'s>){let c=context_for_probe(&m);let p=consume(c,session_for_probe()).close_active().unwrap().into_epoch_inputs().prepare_episode().unwrap();let _=&mut m;drop(p);}",
            "E0502",
            "&mut m",
        ),
        (
            "prepared Maintenance lifetime",
            "fn bad<'m,'s>(p:PreparedWriteEpisode<'m,'s>)->PreparedWriteEpisode<'static,'s>{p}",
            "lifetime may not live long enough",
            "{p}",
        ),
        (
            "episode private construction",
            "fn bad(){let _=PreparedWriteEpisode{inputs:panic!()};}",
            "E0451",
            "PreparedWriteEpisode{inputs:panic!()}",
        ),
        (
            "episode cannot clone",
            "fn bad(p:PreparedWriteEpisode<'_,'_>){let _=p.clone();}",
            "E0599",
            "p.clone()",
        ),
        (
            "episode no extraction",
            "fn bad(p:PreparedWriteEpisode<'_,'_>){drop(p.inputs);}",
            "E0616",
            "p.inputs",
        ),
        (
            "epoch consumed by preparation",
            "fn bad(p:WriteEpochInputs<'_,'_>){let _=p.prepare_episode();drop(p);}",
            "E0382",
            "drop(p)",
        ),
        (
            "episode cannot classify",
            "fn bad(p:PreparedWriteEpisode<'_,'_>){let _=p.classify_session();}",
            "E0599",
            "p.classify_session()",
        ),
        (
            "episode state lifetime",
            "fn bad<'m,'s>(p:PreparedWriteEpisode<'m,'s>)->PreparedWriteEpisode<'m,'static>{p}",
            "lifetime may not live long enough",
            "{p}",
        ),
        (
            "view outlives owner",
            "fn bad<'a>(p:WriteEpochInputs<'_,'_>)->EpochVerificationView<'a>{p.with_verification(|v|v).unwrap()}",
            "lifetime may not live long enough",
            "|v|v",
        ),
        (
            "view outer callback escape",
            "fn bad<'a>(a:&owner::tauri::AppHandle,c:PreparedRestore)->EpochVerificationView<'a>{owner::with_restore_context(a,c,std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),|c|{let e=consume(c,session_for_probe()).close_active().unwrap().into_epoch_inputs();Ok(e.with_verification(|v|v).unwrap())}).unwrap()}",
            "lifetime may not live long enough",
            "|v|v",
        ),
        (
            "view escape",
            "fn bad<'a>(p:&WriteEpochInputs<'_,'_>)->EpochVerificationView<'a>{p.with_verification(|v|v).unwrap()}",
            "lifetime may not live long enough",
            "|v|v",
        ),
        (
            "bytes escape",
            "fn bad<'a>(p:&WriteEpochInputs<'_,'_>)->&'a [u8]{p.with_verification(|v|v.pending_bytes()).unwrap()}",
            "E0515",
            "v.pending_bytes()",
        ),
        (
            "consume borrowed owner",
            "fn bad(p:WriteEpochInputs<'_,'_>){p.with_verification(|v|{drop(p);let _=v.generation();});}",
            "E0505",
            "p.with_verification(|v|{drop(p);let _=v.generation();})",
        ),
        (
            "view private",
            "fn bad(){let _=EpochVerificationView{pending_bytes:&[],session_id:panic!(),operation_id:panic!(),generation:0};}",
            "E0451",
            "EpochVerificationView{pending_bytes:&[],session_id:panic!(),operation_id:panic!(),generation:0}",
        ),
        (
            "view no extraction",
            "fn bad(v:EpochVerificationView<'_>){let _=v.file();}",
            "E0599",
            "v.file()",
        ),
        (
            "view no clone",
            "fn bad(v:EpochVerificationView<'_>){let _=v.clone();}",
            "E0599",
            "v.clone()",
        ),
        (
            "epoch consumes inputs",
            "fn bad(p:WriteInputs<'_,'_>){let _=p.into_epoch_inputs();drop(p);}",
            "E0382",
            "drop(p)",
        ),
        (
            "epoch not clone",
            "fn bad(p:WriteEpochInputs<'_,'_>){let _=p.clone();}",
            "E0599",
            "p.clone()",
        ),
        (
            "epoch private factory",
            "fn bad(){let _=WriteEpochInputs{inputs:panic!()};}",
            "E0451",
            "WriteEpochInputs{inputs:panic!()}",
        ),
        (
            "epoch no extraction",
            "fn bad(p:WriteEpochInputs<'_,'_>){drop(p.inputs);}",
            "E0616",
            "p.inputs",
        ),
        (
            "epoch no SQL",
            "fn bad(p:WriteEpochInputs<'_,'_>){let _=p.connection();}",
            "E0599",
            "p.connection()",
        ),
        (
            "epoch reuse",
            "fn bad(p:WriteEpochInputs<'_,'_>){drop(p);drop(p);}",
            "E0382",
            ";drop(p)",
        ),
        (
            "epoch state lifetime",
            "fn bad<'m,'s>(p:WriteEpochInputs<'m,'s>)->WriteEpochInputs<'m,'static>{p}",
            "lifetime may not live long enough",
            "{p}",
        ),
        (
            "epoch maintenance lifetime",
            "fn bad<'m,'s>(p:WriteEpochInputs<'m,'s>)->WriteEpochInputs<'static,'s>{p}",
            "lifetime may not live long enough",
            "{p}",
        ),
        (
            "epoch callback escape",
            "fn bad<'m,'s>(a:&owner::tauri::AppHandle,c:PreparedRestore)->WriteEpochInputs<'m,'s>{owner::with_restore_context(a,c,std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),|c|Ok(consume(c,session_for_probe()).close_active().unwrap().into_epoch_inputs())).unwrap()}",
            "lifetime may not live long enough",
            "Ok(consume(c,session_for_probe()).close_active().unwrap().into_epoch_inputs())",
        ),
        (
            "reuse after A close",
            "fn bad(p:PendingWrite<'_,'_>){let _=p.close_active();drop(p);}",
            "E0382",
            "drop(p)",
        ),
        (
            "duplicate inputs",
            "fn bad(p:WriteInputs<'_,'_>){let _=p.clone();}",
            "E0599",
            "p.clone()",
        ),
        (
            "free inputs",
            "fn bad(){let _=WriteInputs{owner:panic!()};}",
            "E0451",
            "WriteInputs{owner:panic!()}",
        ),
        (
            "reuse inputs",
            "fn bad(p:WriteInputs<'_,'_>){drop(p);drop(p);}",
            "E0382",
            ";drop(p)",
        ),
        (
            "extend closed owner",
            "fn bad<'m,'s>(p:WriteInputs<'m,'s>)->WriteInputs<'m,'static>{p}",
            "lifetime may not live long enough",
            "{p}",
        ),
        (
            "closed callback escape",
            "fn bad<'m,'s>(a:&owner::tauri::AppHandle,c:PreparedRestore)->WriteInputs<'m,'s>{owner::with_restore_context(a,c,std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),|c|Ok(consume(c,session_for_probe()).close_active().unwrap())).unwrap()}",
            "lifetime may not live long enough",
            "Ok(consume(c,session_for_probe()).close_active().unwrap())",
        ),
        (
            "reuse context",
            "fn bad(c:RestoreContext<'_,'_>){let _=c.publish_write_preparation();drop(c);}",
            "E0382",
            "drop(c)",
        ),
        (
            "reuse owner",
            "fn bad(p:PendingWrite<'_,'_>){drop(p);drop(p);}",
            "E0382",
            ";drop(p)",
        ),
        (
            "reuse session",
            "fn bad<'m,'s>(p:DurableWritePreparation<'m,'s>,s:RecoverySession<'m,'s>){let _=p.prepare_write(s);drop(s);}",
            "E0382",
            "drop(s)",
        ),
        (
            "clone",
            "fn bad(p:PendingWrite<'_,'_>){let _=p.clone();}",
            "E0599",
            "p.clone()",
        ),
        (
            "free pending",
            "fn bad(){let _=PendingWrite{owner:panic!()};}",
            "E0451",
            "PendingWrite{owner:panic!()}",
        ),
        (
            "free durable preparation",
            "fn bad(){let _=DurableWritePreparation{owner:panic!()};}",
            "E0451",
            "DurableWritePreparation{owner:panic!()}",
        ),
        (
            "missing session",
            "fn bad(p:DurableWritePreparation<'_,'_>){let _=p.prepare_write();}",
            "E0061",
            "p.prepare_write()",
        ),
        (
            "flag instead of session",
            "fn bad(p:DurableWritePreparation<'_,'_>){let _=p.prepare_write(true);}",
            "E0308",
            "p.prepare_write(true)",
        ),
        (
            "callback escape",
            "fn bad<'m,'s>(a:&owner::tauri::AppHandle,c:PreparedRestore)->PendingWrite<'m,'s>{owner::with_restore_context(a,c,std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),|c|Ok(consume(c,session_for_probe()))).unwrap()}",
            "lifetime may not live long enough",
            "Ok(consume(c,session_for_probe()))",
        ),
        (
            "extend state",
            "fn bad<'m,'s>(p:PendingWrite<'m,'s>)->PendingWrite<'m,'static>{p}",
            "lifetime may not live long enough",
            "{p}",
        ),
        (
            "extend maintenance",
            "fn bad<'m,'s>(p:PendingWrite<'m,'s>)->PendingWrite<'static,'s>{p}",
            "lifetime may not live long enough",
            "{p}",
        ),
    ] {
        compile(probe).assert_named_error(name, reason, operation);
    }
}

#[test]
fn source_phase_compiler_checks_actual_resource_variants() {
    let source = include_str!("../../write_preparation/active_close.rs");
    // Real declarations and borrow method. Only adjacent backend resources are
    // opaque stubs; no runtime closed resources are fabricated by this harness.
    let context_source = include_str!("../../../../restore_context.rs");
    let common = format!(
        r#"
        mod model {{
            struct PreparedRestore;
            struct PreparedCloseFailure;
            struct ClosedPreparedRestore;
            struct VerifiedProtection<'m,'s>(std::marker::PhantomData<(&'m (), &'s ())>);
            struct ProtectionRecord<'m,'s>(std::marker::PhantomData<(&'m (), &'s ())>);
            enum ActiveCloseError {{ Binding }}
            {}
            {}
            {}
            {}
            {}
            {}
            {}
            {}
            INNER_PROBE
        }}
        OUTER_PROBE
    "#,
        declaration(source, "struct LiveSources"),
        declaration(source, "enum SourcePhase"),
        declaration(source, "impl<'m, 's> SourcePhase"),
        declaration(context_source, "struct TerminalPolicy"),
        declaration(context_source, "enum TerminalPhase"),
        declaration(context_source, "impl TerminalPolicy"),
        declaration(source, "struct BTransferGuard"),
        declaration(source, "impl Drop for BTransferGuard")
    );
    let dir = tempfile::TempDir::new().unwrap();
    let compiler = crate::compiler_probe::CompilerProbe::new(dir.path(), false);
    let compile = |inside: &str, outside: &str| {
        let source = common
            .replace("INNER_PROBE", inside)
            .replace("OUTER_PROBE", outside);
        compiler.compile("", &source)
    };
    let positive = compile(
        "fn valid<'m,'s>(b:PreparedRestore,c:VerifiedProtection<'m,'s>)->SourcePhase<'m,'s>{SourcePhase::Live(LiveSources{incoming:Some(b),protection:Some(c)})} fn guarded<'p>(policy:&'p TerminalPolicy,b:PreparedRestore)->BTransferGuard<'p>{BTransferGuard{terminal_policy:policy,incoming:Some(b),outcome:None}}",
        "",
    );
    positive.assert_success();
    for (inside, outside, reason, operation) in [
        (
            "fn bad(g:BTransferGuard<'_>){let _=g.clone();}",
            "",
            "E0599",
            "g.clone()",
        ),
        (
            "fn require_copy<T:Copy>(){} fn bad(){require_copy::<BTransferGuard<'_>>();}",
            "",
            "E0277",
            "require_copy::<BTransferGuard",
        ),
        (
            "fn bad(g:BTransferGuard<'_>){drop(g);drop(g);}",
            "",
            "E0382",
            ";drop(g)",
        ),
        (
            "fn bad(g:BTransferGuard<'_>)->Option<PreparedRestore>{g.incoming}",
            "",
            "E0509",
            "g.incoming",
        ),
        (
            "fn bad(g:BTransferGuard<'_>)->Option<Result<ClosedPreparedRestore,PreparedCloseFailure>>{g.outcome}",
            "",
            "E0509",
            "g.outcome",
        ),
        (
            "fn bad(g:BTransferGuard<'_>){g.into_outcome();}",
            "",
            "E0599",
            "g.into_outcome()",
        ),
        (
            "fn bad(g:BTransferGuard<'_>){g.take();}",
            "",
            "E0599",
            "g.take()",
        ),
        (
            "fn bad(g:BTransferGuard<'_>){g.try_close();}",
            "",
            "E0599",
            "g.try_close()",
        ),
        (
            "fn bad(p:&TerminalPolicy,b:PreparedRestore){let _=BTransferGuard::new(p,b);}",
            "",
            "E0599",
            "BTransferGuard::new(p,b)",
        ),
        (
            "fn bad(g:BTransferGuard<'_>){g.into_completion_proof();}",
            "",
            "E0599",
            "g.into_completion_proof()",
        ),
        (
            "fn bad(g:BTransferGuard<'_>){let _:ClosedPreparedRestore=g;}",
            "",
            "E0308",
            "=g;",
        ),
        (
            "fn bad<'p>(g:BTransferGuard<'p>)->BTransferGuard<'static>{g}",
            "",
            "lifetime may not live long enough",
            "{g}",
        ),
        (
            "",
            "fn bad(g:model::BTransferGuard<'_>){drop(g);}",
            "E0603",
            "model::BTransferGuard",
        ),
        (
            "fn bad(p:SourcePhase<'_,'_>){drop(p);drop(p);}",
            "",
            "E0382",
            ";drop(p)",
        ),
        (
            "fn bad(p:SourcePhase<'_,'_>){let _=p.clone();}",
            "",
            "E0599",
            "p.clone()",
        ),
        (
            "fn bad<'m,'s>(b:PreparedRestore,c:VerifiedProtection<'m,'s>){let _=SourcePhase::BClosed{incoming:Some(b),protection:Some(c),record:None};}",
            "",
            "E0308",
            "Some(b)",
        ),
        (
            "fn bad(p:SourcePhase<'_,'_>){if let SourcePhase::BClosed{incoming:_,protection,..}=p{let _:ClosedPreparedRestore=protection;}}",
            "",
            "E0308",
            "=protection;",
        ),
        (
            "fn bad(b:Option<PreparedRestore>){let _:ClosedPreparedRestore=b;}",
            "",
            "E0308",
            "=b;",
        ),
        (
            "fn bad(){let _:ClosedPreparedRestore=None::<PreparedRestore>;}",
            "",
            "E0308",
            "=None::<PreparedRestore>",
        ),
        (
            "fn bad(p:SourcePhase<'_,'_>){let _:ClosedPreparedRestore=p;}",
            "",
            "E0308",
            "=p;",
        ),
        (
            "fn bad(p:SourcePhase<'_,'_>){p.into_completion_proof();}",
            "",
            "E0599",
            "p.into_completion_proof()",
        ),
        (
            "fn bad<'m,'s>(p:SourcePhase<'m,'s>)->SourcePhase<'static,'s>{p}",
            "",
            "lifetime may not live long enough",
            "{p}",
        ),
        (
            "",
            "fn bad(p:model::SourcePhase<'_,'_>){drop(p);}",
            "E0603",
            "model::SourcePhase",
        ),
    ] {
        compile(inside, outside).assert_error(reason, operation);
    }
}
