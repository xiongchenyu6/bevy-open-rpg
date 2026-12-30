//! What a conversation is made of: pages someone speaks, and choices with their terms.
//!
//! Authored lines carry their speaker in front: `@linger 灵儿轻声：「…」`, with what the face shows
//! `@linger:sad …`, or with another name on the screen `@final_oracle=白衣人 …`. A line without a mark
//! is narration. Before all that, `#meeting …` names the painting that is seen behind the words, and `>aunt …`
//! somebody of the place who comes over while the line is told.

use super::{
    event::portrait,
    narrative::{Gain, Terms},
};

/// Everyone who can speak: the portrait in `assets/faces` and the name.
pub const FACES: [(&str, &str); 41] = [
    ("hero", "李逍遥"),
    ("linger", "赵灵儿"),
    ("yueheng", "林月衡"),
    ("nanyao", "南瑶"),
    ("aunt", "婶婶"),
    ("herb_healer", "采药婶"),
    ("bamboo_scout", "猎户家的小子"),
    ("cave_priestess", "洞天守阵人"),
    ("merchant", "货郎"),
    ("plague_elder", "老村正"),
    ("shrine_keeper", "荒寺守铃人"),
    ("capital_envoy", "京城暗使"),
    ("mansion_spy", "擦镜的侍女"),
    ("tribal_chief", "南疆鼓使"),
    ("final_oracle", "旧梦引路人"),
    ("fox_spirit", "阿狸"),
    ("boatman", "老船夫"),
    ("boatman_young", "年轻船工"),
    ("lantern_girl", "小女孩"),
    ("old_doctor", "老医"),
    ("villager_m", "村民"),
    ("villager_f", "船家嫂子"),
    ("qin_player", "苏弦"),
    ("taoist", "白发道人"),
    ("escort", "老镖头"),
    ("city_lady", "京城女子"),
    ("city_man", "京城商人"),
    ("guard", "府中护卫"),
    ("scholar", "书生"),
    ("monk", "和尚"),
    ("tribal_woman", "苗家姑娘"),
    ("tanuki", "狸猫"),
    ("old_dragon", "老蛟"),
    ("old_monkey", "老猴庙祝"),
    ("mountain_fiend", "赤鬼山妖"),
    ("moon_wraith", "月魄妖"),
    ("miasma_root", "瘴母根"),
    ("mirror_minister", "照影国师"),
    ("dream_eclipse", "宿命水影"),
    ("river_demon", "河魇蛟"),
    ("thunder_qilin", "雷麟"),
];

/// What a face can show besides calm: joy, worry or grief, anger or resolve, fright or hurt.
#[cfg(test)]
pub const MOODS: [&str; 4] = ["glad", "sad", "firm", "hurt"];

pub fn name_of(face: &str) -> &'static str {
    FACES
        .iter()
        .find(|(id, _)| *id == face)
        .map_or("", |(_, name)| name)
}

/// One page: who speaks, what they say, and what changes hands with it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Page {
    /// Speaker and the name to show, nobody for narration.
    pub who: Option<(String, String)>,
    /// What the speaker's face shows, nothing while it is calm.
    pub mood: Option<String>,
    /// The great moment that is seen behind the words, one of [`super::plate::PLATES`].
    pub plate: Option<String>,
    /// Who comes over meanwhile and sees to whoever lies there.
    pub comes: Option<String>,
    pub text: String,
    pub gains: Vec<Gain>,
}

/// The mark at the beginning of a line, and the line without it.
fn marked(line: &str, sign: char) -> Option<(&str, &str)> {
    line.strip_prefix(sign)?.split_once(' ')
}

/// A mark, and what it adds behind `sign`.
fn added(mark: &str, sign: char) -> (&str, Option<&str>) {
    mark.split_once(sign)
        .map_or((mark, None), |(mark, more)| (mark, Some(more)))
}

impl Page {
    pub fn new(line: impl AsRef<str>) -> Self {
        let line = line.as_ref();
        let (comes, line) = match marked(line, '>') {
            Some((who, line)) => (Some(who.into()), line),
            None => (None, line),
        };
        let (plate, line) = match marked(line, '#') {
            Some((plate, line)) => (Some(plate.into()), line),
            None => (None, line),
        };
        let Some((mark, text)) = marked(line, '@') else {
            return Self {
                plate,
                comes,
                text: line.into(),
                ..Default::default()
            };
        };
        let (face, name) = added(mark, '=');
        let (face, mood) = added(face, ':');
        Self {
            who: Some((face.into(), name.unwrap_or(name_of(face)).into())),
            mood: mood.map(Into::into),
            plate,
            comes,
            text: text.into(),
            gains: Vec::new(),
        }
    }

    /// The speaker's portrait, with the face that goes with the words.
    pub fn portrait(&self) -> Option<String> {
        let (face, _) = self.who.as_ref()?;
        Some(match &self.mood {
            Some(mood) => portrait(&format!("{face}_{mood}")),
            None => portrait(face),
        })
    }

    pub fn with(self, gains: Vec<Gain>) -> Self {
        Self { gains, ..self }
    }
}

/// Pages of authored lines. Short narration in a row shares a page, unless the picture behind it changes.
pub fn pages<S: AsRef<str>>(lines: impl IntoIterator<Item = S>) -> Vec<Page> {
    const FULL: usize = 96;
    let mut pages: Vec<Page> = Vec::new();
    for page in lines.into_iter().map(Page::new) {
        match pages.last_mut() {
            Some(last)
                if last.who.is_none()
                    && page.who.is_none()
                    && page.comes.is_none()
                    && last.plate == page.plate
                    && last.text.chars().count() + page.text.chars().count() <= FULL =>
            {
                last.text.push_str(&page.text);
            }
            _ => pages.push(page),
        }
    }
    pages
}

/// Something the player can answer with.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Choice {
    pub label: String,
    /// Its picture: the choice is a card instead of a line.
    pub card: Option<String>,
    /// What it is good for, said when it is the chosen one.
    pub about: Option<&'static str>,
    pub terms: Terms,
}

impl Choice {
    pub fn new(label: impl Into<String>, terms: Terms) -> Self {
        Self {
            label: label.into(),
            card: None,
            about: None,
            terms,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{content, plate::PLATES};
    use super::*;

    #[test]
    fn a_mark_names_the_speaker_and_leaves_the_text() {
        let page = Page::new("@final_oracle=白衣人 你一子破局！");
        assert_eq!(page.who, Some(("final_oracle".into(), "白衣人".into())));
        assert_eq!(page.text, "你一子破局！");
        assert_eq!(Page::new("@linger 好。").who.unwrap().1, "赵灵儿");
        assert_eq!(Page::new("风停了。").who, None);
    }

    #[test]
    fn a_mark_can_change_the_face_and_bring_a_painting() {
        let page = Page::new("#meeting @linger:sad=送药的少女 「搭把手。」");
        assert_eq!(page.who, Some(("linger".into(), "送药的少女".into())));
        assert_eq!(page.portrait().as_deref(), Some("faces/linger_sad.webp"));
        assert_eq!(page.plate.as_deref(), Some("meeting"));
        assert_eq!(page.text, "「搭把手。」");
        let calm = Page::new("@linger 好。").portrait();
        assert_eq!(calm.as_deref(), Some("faces/linger.webp"));
        let comes = Page::new(">aunt 婶婶蹲了下去。");
        assert_eq!(comes.comes.as_deref(), Some("aunt"));
        assert_eq!((comes.who, comes.text.as_str()), (None, "婶婶蹲了下去。"));
        let told = Page::new("#meeting 雨下得很急。");
        assert_eq!(
            (told.portrait(), told.text.as_str()),
            (None, "雨下得很急。")
        );
    }

    #[test]
    fn a_painting_begins_a_page_of_its_own() {
        let told = pages(["雨停了。", "#gate 门开着。", "#gate 光漾出来。", "天亮了。"]);
        let told: Vec<(Option<&str>, &str)> = told
            .iter()
            .map(|page| (page.plate.as_deref(), page.text.as_str()))
            .collect();
        let gate = (Some("gate"), "门开着。光漾出来。");
        assert_eq!(told, [(None, "雨停了。"), gate, (None, "天亮了。")]);
    }

    #[test]
    fn every_face_and_painting_that_a_line_names_is_there() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let sources = [
            include_str!("content.rs"),
            include_str!("event.rs"),
            include_str!("mod.rs"),
            include_str!("puzzle.rs"),
            include_str!("stages.rs"),
        ];
        let literals = sources.iter().flat_map(|source| source.split('"'));
        let lines: Vec<Page> = literals
            .filter(|text| text.starts_with(['@', '#', '>']))
            .map(Page::new)
            .collect();
        assert!(lines.len() > 200, "{}", lines.len());
        for page in lines {
            if let Some((who, _)) = &page.who {
                assert!(!name_of(who).is_empty(), "{who} is not in FACES");
            }
            if let Some(mood) = &page.mood {
                assert!(MOODS.contains(&mood.as_str()), "no face is {mood}");
            }
            if let Some(name) = &page.plate {
                assert!(PLATES.iter().any(|plate| plate.name == name), "{name}");
            }
            let painting = page
                .plate
                .as_ref()
                .map(|name| format!("plates/{name}.webp"));
            for file in page.portrait().into_iter().chain(painting) {
                assert!(assets.join(&file).is_file(), "{file} is missing");
            }
        }
    }

    #[test]
    fn speech_is_never_left_without_a_speaker() {
        let mut quiet = Vec::new();
        let mut look = |lines: &[&'static str]| {
            for line in lines {
                let page = Page::new(line);
                let spoken = page.text.starts_with('「') || page.text.contains("：「");
                if spoken && page.who.is_none() {
                    quiet.push(*line);
                }
            }
        };
        for event in &content::EVENTS {
            look(event.lines);
            for option in event.options {
                look(option.success.lines);
                look(option.failure.map_or(&[], |f| f.lines));
            }
        }
        for chapter in 0..content::STORY_SCENES.len() {
            for roll in 0..content::story_count(chapter) {
                let scene = content::pick_story(chapter, roll);
                look(scene.lines);
                for option in scene.options {
                    look(option.outcome.lines);
                }
            }
        }
        // written, not spoken
        quiet.retain(|line| !line.contains("压着一张字条"));
        assert_eq!(quiet, Vec::<&str>::new());
    }
}
