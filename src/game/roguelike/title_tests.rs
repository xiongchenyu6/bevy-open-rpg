use super::super::CHAPTERS;
use super::*;
use crate::game::ui::trial::{self, SHAPES, click, enter, point, press, state, strike, wait};

const JOURNEY: Stand = Stand {
    place: "灵蛇旧寨",
    chapter: "第六卷 · 南疆雷誓",
};

/// The longest names that a journey can stand at.
fn longest() -> Stand {
    let mut stands = Vec::new();
    let mut run = RunState::new(&mut Rng::default());
    for (chapter, def) in CHAPTERS.iter().enumerate() {
        for stage in 0..def.depth {
            (run.chapter, run.stage) = (chapter, stage);
            stands.push(Stand::of(&run));
        }
    }
    let long = |name: fn(&Stand) -> &'static str| {
        let names = stands.iter().map(name);
        names.max_by_key(|name| name.chars().count()).unwrap()
    };
    Stand {
        place: long(|stand| stand.place),
        chapter: long(|stand| stand.chapter),
    }
}

/// The title as it is about to be opened.
fn closed(screen: Vec2, saved: Option<Stand>) -> App {
    let mut app = trial::app(screen);
    app.add_plugins(TitlePlugin)
        .insert_resource(PlayerStats::default())
        .insert_resource(Rng::default());
    let assets = app.world().resource::<AssetServer>();
    let picture = FirstPicture {
        ready: true,
        ..FirstPicture::load(assets, Canvas(screen))
    };
    app.insert_resource(picture);
    app.world_mut().resource_mut::<Menu>().saved = saved;
    enter(&mut app, AppState::Title);
    app
}

fn open_title(saved: Option<Stand>) -> App {
    let mut app = closed(SHAPES[0], saved);
    wait(&mut app, 1.0);
    app
}

fn menu(app: &App) -> Menu {
    *app.world().resource::<Menu>()
}

#[test]
fn everything_fits_on_every_screen() {
    for screen in SHAPES {
        let mut app = closed(screen, None);
        app.world_mut().resource_mut::<Menu>().bygone = true;
        wait(&mut app, 1.0);
        trial::assert_fits(&mut app, "the title before an old journey");
        for saved in [None, Some(longest())] {
            let mut app = closed(screen, saved);
            wait(&mut app, 1.0);
            trial::assert_fits(&mut app, "the title");
            if saved.is_some() {
                press(&mut app, |keys| keys.down = true);
                press(&mut app, |keys| keys.confirm = true);
                wait(&mut app, 0.3);
                assert!(menu(&app).sure);
                trial::assert_fits(&mut app, "the title that asks again");
            }
        }
    }
}

#[test]
fn a_painting_that_cannot_be_had_does_not_keep_the_title_closed() {
    let mut app = closed(SHAPES[0], None);
    let assets = app.world().resource::<AssetServer>();
    let lost = FirstPicture {
        painting: Canvases::load(assets, "ui/title/nowhere.webp"),
        ..FirstPicture::load(assets, Canvas(SHAPES[0]))
    };
    app.insert_resource(lost);
    for _ in 0..2000 {
        std::thread::sleep(std::time::Duration::from_millis(2));
        wait(&mut app, 0.1);
        if app.world().resource::<FirstPicture>().listening() {
            return;
        }
    }
    panic!("the title waits for ever");
}

#[test]
fn without_a_saved_journey_one_press_begins_one() {
    let mut app = open_title(None);
    press(&mut app, |keys| keys.confirm = true);
    app.update();
    assert_eq!(state(&app), AppState::NodeMap);
    let run = app.world().resource::<RunState>();
    assert_eq!((run.chapter, run.stage), (0, 0));
}

#[test]
fn whoever_comes_back_to_a_journey_from_before_is_told() {
    let told = |bygone: bool| {
        let mut app = open_title(None);
        app.world_mut().resource_mut::<Menu>().bygone = bygone;
        enter(&mut app, AppState::Battle);
        enter(&mut app, AppState::Title);
        wait(&mut app, 1.0);
        let mut words = app.world_mut().query::<&Text>();
        let words: String = words
            .iter(app.world())
            .map(|text| text.0.as_str())
            .collect();
        words.contains("故事已重写")
    };
    assert!(told(true));
    assert!(!told(false));
}

#[test]
fn a_saved_journey_is_gone_on_with_unless_the_player_presses_twice() {
    let saved = Menu {
        saved: Some(JOURNEY),
        ..default()
    };
    assert_eq!(saved.clone().press(), Some(Entry::GoOn));
    let mut anew = saved;
    anew.select(1);
    assert_eq!(anew.press(), None);
    assert_eq!(anew.press(), Some(Entry::Anew));
}

#[test]
fn looking_elsewhere_takes_the_question_back() {
    let mut app = open_title(Some(JOURNEY));
    for leave in [(|keys| keys.up = true) as fn(&mut Intent), |keys| {
        keys.cancel = true
    }] {
        press(&mut app, |keys| keys.down = true);
        press(&mut app, |keys| keys.confirm = true);
        assert!(menu(&app).sure);
        press(&mut app, leave);
        assert!(!menu(&app).sure);
    }
    assert_eq!(state(&app), AppState::Title);
}

#[test]
fn pointing_previews_and_pressing_decides() {
    let mut app = open_title(Some(JOURNEY));
    let anew = |choice: &Choice| choice.0 == 1;
    point(&mut app, anew);
    assert_eq!((menu(&app).selected, menu(&app).sure), (1, false));
    click(&mut app, anew);
    assert!(menu(&app).sure);
    assert_eq!(state(&app), AppState::Title);
    click(&mut app, anew);
    assert_eq!(state(&app), AppState::NodeMap);
}

#[test]
fn a_digit_stands_for_an_entry_that_is_there() {
    let mut app = open_title(None);
    strike(&mut app, KeyCode::Digit2);
    assert_eq!(state(&app), AppState::Title);
    strike(&mut app, KeyCode::Digit1);
    assert_eq!(state(&app), AppState::NodeMap);
}

#[test]
fn a_press_before_the_picture_is_there_decides_nothing() {
    let mut app = closed(SHAPES[0], None);
    let coming = app.world().resource::<Assets<Image>>().reserve_handle();
    let mut picture = app.world_mut().resource_mut::<FirstPicture>();
    (picture.ready, picture.pieces[0]) = (false, coming);
    wait(&mut app, 0.5);
    press(&mut app, |keys| keys.confirm = true);
    wait(&mut app, 0.5);
    assert_eq!(state(&app), AppState::Title);
}

#[test]
fn a_screen_of_another_shape_gets_its_own_picture() {
    let mut app = open_title(None);
    let wide: Vec<_> = app.world().resource::<FirstPicture>().files().collect();
    app.insert_resource(Canvas(SHAPES[2]));
    app.update();
    let tall: Vec<_> = app.world().resource::<FirstPicture>().files().collect();
    assert_ne!(wide[0], tall[0]);
    assert_eq!(wide[1..], tall[1..]);
}

#[test]
fn the_picture_gives_way_to_the_pointer_without_a_jump() {
    let mut app = open_title(Some(JOURNEY));
    let gaze = |app: &App| {
        let vistas = app.world().resource::<Assets<Vista>>();
        vistas.iter().map(|(_, vista)| vista.scene.gaze).next()
    };
    assert_eq!(gaze(&app), Some(Vec2::ZERO));
    point(&mut app, |choice: &Choice| choice.0 == 1);
    let first = gaze(&app).unwrap().length();
    wait(&mut app, 3.0);
    let last = gaze(&app).unwrap();
    assert!(
        first > 0.0 && first < last.length() * 0.2,
        "{first} of {last}"
    );
    assert!(last.abs().max_element() <= GAZE);
}
