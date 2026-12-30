//! What waits at the marked spots of a stage.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Fight,  // 遭遇
    Elite,  // 强袭
    Event,  // 奇遇
    Story,  // 情缘 / 剧情
    Rest,   // 歇脚
    Market, // 集市
    Puzzle, // 机关(晶石/河灯/瘴铃/镜/雷鼓/梦灯；主线必清)
    Boss,   // 首领
    Chest,  // 宝箱(可见、可选；开出财物/法宝，也可能是宝箱妖)
    Spring, // 灵泉(可见、可选；一次性回血)
    Guide,  // 乡人(可见、可选；会托一件小事)
}

impl NodeKind {
    /// 可选目标(宝箱/灵泉/路人)不计入「清完标记开门」的判定。
    pub fn optional(self) -> bool {
        matches!(self, NodeKind::Chest | NodeKind::Spring | NodeKind::Guide)
    }

    /// The way on stays closed until it is done. A fire or a stall is an offer, not a duty.
    pub fn needed(self) -> bool {
        !self.optional() && !matches!(self, NodeKind::Rest | NodeKind::Market)
    }

    pub fn label(self) -> &'static str {
        match self {
            NodeKind::Fight => "拦路的妖物",
            NodeKind::Elite => "强敌",
            NodeKind::Event => "奇遇",
            NodeKind::Story => "要紧的事",
            NodeKind::Rest => "歇脚处",
            NodeKind::Market => "货摊",
            NodeKind::Puzzle => "机关",
            NodeKind::Boss => "此行的大敌",
            NodeKind::Chest => "宝箱",
            NodeKind::Spring => "清水",
            NodeKind::Guide => "指路的人",
        }
    }
}
