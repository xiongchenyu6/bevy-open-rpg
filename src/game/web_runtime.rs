//! Delay shared-world IO until the first stage has been prepared.
//! Handles remain real AssetServer handles; the gate delays IO, not identity.
#[cfg(any(target_arch = "wasm32", test))]
use std::{
    future::poll_fn,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    task::{Poll, Waker},
};

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Default)]
struct ReadGate {
    open: AtomicBool,
    waiters: Mutex<Vec<Waker>>,
}
#[cfg(any(target_arch = "wasm32", test))]
impl ReadGate {
    async fn wait(&self) {
        poll_fn(|context| {
            let mut waiters = self.waiters.lock().unwrap();
            if self.open.load(Ordering::Acquire) {
                Poll::Ready(())
            } else {
                if !waiters.iter().any(|w| w.will_wake(context.waker())) {
                    waiters.push(context.waker().clone());
                }
                Poll::Pending
            }
        })
        .await
    }
    fn release(&self) {
        self.open.store(true, Ordering::Release);
        for waker in self.waiters.lock().unwrap().drain(..) {
            waker.wake();
        }
    }
}
/// What a browser loads before the game starts. `tools/generate_web_manifest.py` reads the same list.
#[cfg(any(target_arch = "wasm32", test))]
const TITLE_ASSETS: &str = include_str!("../../tools/title_assets.txt");
#[cfg(any(target_arch = "wasm32", test))]
fn menu_asset(path: &std::path::Path) -> bool {
    TITLE_ASSETS.lines().any(|root| path.starts_with(root))
}

/// Where the files of a stage are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Files {
    Here,
    /// A browser is fetching them.
    Coming,
    /// Nobody has asked for them, or the player has called it off.
    Missing,
}

/// A stage by its chapter and its place in it.
pub type StageAt = (usize, usize);

/// Outside a browser every stage is installed.
#[cfg(not(target_arch = "wasm32"))]
pub fn stage_files(_stage: StageAt) -> Files {
    Files::Here
}

/// Asks for the files of a stage if they are missing, and says where they are.
#[cfg(not(target_arch = "wasm32"))]
pub fn fetch_stage(stage: StageAt, _on_the_way: bool) -> Files {
    stage_files(stage)
}

/// How fast conversations are written, as a multiple of the usual speed. The page's settings decide.
#[cfg(not(target_arch = "wasm32"))]
pub fn writing_pace() -> f32 {
    1.0
}

#[cfg(target_arch = "wasm32")]
use bevy::asset::io::{AssetReader, AssetReaderError, PathStream, Reader};
#[cfg(any(target_arch = "wasm32", test))]
use std::path::Path;
#[cfg(target_arch = "wasm32")]
struct DemandReader<R> {
    inner: R,
    gate: std::sync::Arc<ReadGate>,
}
#[cfg(target_arch = "wasm32")]
impl<R: AssetReader> AssetReader for DemandReader<R> {
    async fn read<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        if !menu_asset(path) {
            self.gate.wait().await;
        }
        self.inner.read(path).await
    }
    async fn read_meta<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        if !menu_asset(path) {
            self.gate.wait().await;
        }
        self.inner.read_meta(path).await
    }
    async fn read_directory<'a>(
        &'a self,
        path: &'a Path,
    ) -> Result<Box<PathStream>, AssetReaderError> {
        self.inner.read_directory(path).await
    }
    async fn is_directory<'a>(&'a self, path: &'a Path) -> Result<bool, AssetReaderError> {
        self.inner.is_directory(path).await
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use super::*;
    use bevy::{
        asset::io::{AssetSourceBuilder, AssetSourceId, wasm::HttpWasmAssetReader},
        prelude::*,
    };
    use js_sys::wasm_bindgen::JsCast;
    use std::sync::Arc;
    #[derive(Resource)]
    struct DemandGate(Arc<ReadGate>);
    fn value(key: &str) -> js_sys::wasm_bindgen::JsValue {
        web_sys::window()
            .and_then(|w| js_sys::Reflect::get(w.as_ref(), &key.into()).ok())
            .unwrap_or_default()
    }
    fn set(key: &str, value: impl Into<js_sys::wasm_bindgen::JsValue>) {
        if let Some(w) = web_sys::window() {
            let _ = js_sys::Reflect::set(w.as_ref(), &key.into(), &value.into());
        }
    }
    fn call(key: &str, args: &[js_sys::wasm_bindgen::JsValue]) {
        if let Some(w) = web_sys::window()
            && let Some(f) = value(key).dyn_ref::<js_sys::Function>()
        {
            let a = js_sys::Array::new();
            for v in args {
                a.push(v);
            }
            let _ = f.apply(w.as_ref(), &a);
        }
    }
    pub fn install(app: &mut App) {
        let gate = Arc::new(ReadGate::default());
        let reader_gate = gate.clone();
        app.register_asset_source(
            AssetSourceId::Default,
            AssetSourceBuilder::new(move || {
                Box::new(DemandReader {
                    inner: HttpWasmAssetReader::new("assets"),
                    gate: reader_gate.clone(),
                })
            }),
        )
        .insert_resource(DemandGate(gate))
        .add_systems(
            PreUpdate,
            bridge.after(super::super::input::gather_keyboard_intent),
        )
        .add_systems(Update, go_home);
    }
    pub fn writing_pace() -> f32 {
        value("loveWritingPace").as_f64().unwrap_or(1.0) as f32
    }
    /// The page's settings lead back to the title. The journey goes on from where it was saved last.
    fn go_home(
        state: Res<State<super::super::AppState>>,
        mut next: ResMut<NextState<super::super::AppState>>,
        mut dialogue: ResMut<super::super::roguelike::event::RunDialogue>,
    ) {
        if value("loveGoHome").as_bool() != Some(true) {
            return;
        }
        set("loveGoHome", false);
        if *state.get() != super::super::AppState::Title {
            *dialogue = default();
            next.set(super::super::AppState::Title);
        }
    }
    /// The page calls the stages 1.1 to 7.11.
    fn name((chapter, stage): StageAt) -> String {
        format!("{}.{}", chapter + 1, stage + 1)
    }
    pub fn stage_files(stage: StageAt) -> Files {
        let state = value("loveStageDownload");
        let field = |k: &str| js_sys::Reflect::get(&state, &k.into()).ok()?.as_string();
        if field("stage") != Some(name(stage)) {
            return Files::Missing;
        }
        match field("status").as_deref() {
            Some("ready") => Files::Here,
            Some("downloading") => Files::Coming,
            _ => Files::Missing,
        }
    }
    pub fn fetch_stage(stage: StageAt, on_the_way: bool) -> Files {
        if stage_files(stage) == Files::Missing {
            call("lovePrepareStage", &[name(stage).into(), on_the_way.into()]);
        }
        stage_files(stage)
    }
    fn bridge(
        state: Option<Res<State<super::super::AppState>>>,
        font: Option<Res<super::super::core::GameFont>>,
        first: Option<Res<super::super::roguelike::title::FirstPicture>>,
        assets: Res<AssetServer>,
        gate: Res<DemandGate>,
        dialogue: Option<Res<super::super::roguelike::event::RunDialogue>>,
        book: Option<Res<super::super::roguelike::book::InventoryOpen>>,
        atlas: Option<Res<super::super::roguelike::atlas::Atlas>>,
        mut intent: Option<ResMut<super::super::Intent>>,
        mut clock: ResMut<Time<Virtual>>,
        mut previous: Local<Option<super::super::AppState>>,
    ) {
        let Some(state) = state else {
            return;
        };
        if previous.as_ref() != Some(state.get()) {
            set("loveState", format!("{:?}", state.get()));
            if *state.get() == super::super::AppState::Title {
                call("loveReleaseStages", &[]);
                set("loveStageDownload", js_sys::wasm_bindgen::JsValue::NULL);
            }
            *previous = Some(*state.get());
        }
        set("loveDialogue", dialogue.is_some_and(|d| d.active));
        let reading = book.is_some_and(|book| book.0) || atlas.is_some_and(|a| a.is_open());
        set("loveReading", reading);
        if let (Some(font), Some(first)) = (font, first) {
            for file in font.files().chain(first.files()) {
                if let Some(bevy::asset::LoadState::Failed(error)) = assets.get_load_state(file) {
                    set("loveUiError", error.to_string());
                }
            }
            if first.listening() && font.files().all(|file| assets.is_loaded(file)) {
                set("loveUiReady", true);
            }
        }
        let download = value("loveStageDownload");
        let ready = js_sys::Reflect::get(&download, &"status".into())
            .ok()
            .and_then(|v| v.as_string())
            .as_deref()
            == Some("ready");
        if ready {
            gate.0.release();
        }
        let Some(mut intent) = intent.take() else {
            return;
        };
        if value("loveMenuOpen").as_bool() == Some(true)
            || value("loveDownloadsOpen").as_bool() == Some(true)
        {
            intent.clear();
            clock.pause();
            return;
        }
        clock.unpause();
    }
}
#[cfg(target_arch = "wasm32")]
pub use browser::{fetch_stage, install, stage_files, writing_pace};

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        future::Future,
        pin::pin,
        sync::Arc,
        task::{Context, Wake},
    };
    #[derive(Default)]
    struct Signal(AtomicBool);
    impl Wake for Signal {
        fn wake(self: Arc<Self>) {
            self.0.store(true, Ordering::Release);
        }
    }
    #[test]
    fn pending_asset_reads_wake_only_after_preparation_and_future_reads_pass() {
        let gate = ReadGate::default();
        let signal = Arc::new(Signal::default());
        let waker = Waker::from(signal.clone());
        let mut context = Context::from_waker(&waker);
        let mut pending = pin!(gate.wait());
        assert!(pending.as_mut().poll(&mut context).is_pending());
        assert!(!signal.0.load(Ordering::Acquire));
        gate.release();
        assert!(signal.0.load(Ordering::Acquire));
        assert!(pending.as_mut().poll(&mut context).is_ready());
        assert!(pin!(gate.wait()).as_mut().poll(&mut context).is_ready());
    }
    #[test]
    fn only_what_the_title_shows_is_loaded_before_a_stage() {
        for shown in crate::game::roguelike::title::SHOWN {
            assert!(menu_asset(Path::new(shown)), "{shown} would never come");
        }
        assert!(menu_asset(Path::new("fonts/body.ttf")));
        for later in ["ui/paper/scroll.webp", "ui/icons/coin.webp", "places/ferry"] {
            assert!(!menu_asset(Path::new(later)), "{later} can wait");
        }
    }
}
