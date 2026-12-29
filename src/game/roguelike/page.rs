//! What a conversation is made of: pages someone speaks, and choices with their terms.
//!
//! Authored lines carry their speaker in front: `@linger 灵儿轻声：「…」`, or with another name on
//! the screen `@final_oracle=白衣人 …`. A line without a mark is narration.

use super::narrative::{Gain, Terms};

/// Everyone who can speak: the portrait in `assets/faces` and the name.
pub const FACES: [(&str, &str); 40] = [
    ("hero", "李逍遥"),
    ("linger", "赵灵儿"),
    ("yueheng", "林月衡"),
    ("nanyao", "南瑶"),
    ("aunt", "婶婶"),
    ("herb_healer", "采药婶"),
    ("bamboo_scout", "竹林斥候"),
    ("cave_priestess", "洞天守阵人"),
    ("merchant", "货郎"),
    ("plague_elder", "疫村长者"),
    ("shrine_keeper", "荒寺守铃人"),
    ("capital_envoy", "京城暗使"),
    ("mansion_spy", "府中线人"),
    ("tribal_chief", "南疆鼓使"),
    ("final_oracle", "旧梦引路人"),
    ("fox_spirit", "阿狸"),
    ("boatman", "老船夫"),
    ("lantern_girl", "小女孩"),
    ("old_doctor", "老医"),
    ("villager_m", "村民"),
    ("villager_f", "村妇"),
    ("qin_player", "苏弦"),
    ("taoist", "白发道人"),
    ("escort", "老镖头"),
    ("scholar", "书生"),
    ("monk", "庙祝"),
    ("city_lady", "京城女子"),
    ("city_man", "京城商人"),
    ("guard", "府中护卫"),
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
    pub text: String,
    pub gains: Vec<Gain>,
}

impl Page {
    pub fn new(line: impl AsRef<str>) -> Self {
        let line = line.as_ref();
        let Some((mark, text)) = line
            .strip_prefix('@')
            .and_then(|marked| marked.split_once(' '))
        else {
            return Self {
                text: line.into(),
                ..Default::default()
            };
        };
        let (face, name) = mark.split_once('=').unwrap_or((mark, name_of(mark)));
        Self {
            who: Some((face.into(), name.into())),
            text: text.into(),
            gains: Vec::new(),
        }
    }

    /// A line written as `赵灵儿：……`.
    pub fn script(line: &str) -> Self {
        let spoken = line.split_once('：').and_then(|(name, text)| {
            let (face, _) = FACES.iter().find(|(_, known)| *known == name)?;
            Some((face, name, text))
        });
        match spoken {
            Some((face, name, text)) => Self {
                who: Some((face.to_string(), name.into())),
                text: format!("「{text}」"),
                gains: Vec::new(),
            },
            None => Self::new(line),
        }
    }

    pub fn with(self, gains: Vec<Gain>) -> Self {
        Self { gains, ..self }
    }
}

/// Pages of authored lines. Short narration in a row shares a page.
pub fn pages<S: AsRef<str>>(lines: impl IntoIterator<Item = S>) -> Vec<Page> {
    const FULL: usize = 96;
    let mut pages: Vec<Page> = Vec::new();
    for page in lines.into_iter().map(Page::new) {
        match pages.last_mut() {
            Some(last)
                if last.who.is_none()
                    && page.who.is_none()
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
    /// Picture of `assets/ui/cards`: the choice is a card instead of a line.
    pub card: Option<&'static str>,
    pub terms: Terms,
}

impl Choice {
    pub fn new(label: impl Into<String>, terms: Terms) -> Self {
        Self {
            label: label.into(),
            card: None,
            terms,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::content;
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
    fn everyone_who_speaks_has_a_portrait() {
        let source = include_str!("content.rs");
        let speakers: Vec<&str> = source
            .split("\"@")
            .skip(1)
            .filter_map(|rest| rest.split([' ', '=']).next())
            .collect();
        assert!(speakers.len() > 90);
        for who in speakers {
            assert!(!name_of(who).is_empty(), "{who} is not in FACES");
        }
    }

    #[test]
    fn speech_is_never_left_without_a_speaker() {
        let mut quiet = Vec::new();
        let mut look = |lines: &[&'static str]| {
            for line in lines {
                let spoken = line.starts_with('「') || line.contains("：「");
                if spoken && !line.starts_with('@') {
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
        quiet.retain(|line| {
            ![
                "案上留着字条",
                "泉边石刻",
                "石上刻着",
                "刻下一行字",
                "临别写了",
                "两扇门",
            ]
            .iter()
            .any(|written| line.contains(written))
        });
        assert_eq!(quiet, Vec::<&str>::new());
    }
}
