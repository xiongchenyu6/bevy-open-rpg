//! Errands for the locals who stand by the road: what they know, what they ask, how they thank.

use super::{
    RunState,
    content::Effect,
    graph::NodeKind,
    narrative::{self, Gain},
    page::{self, Page},
    scene::RunSceneState,
    stages::guide_actor,
};
use crate::game::{
    core::{PlayerStats, Rng},
    journey::MapKind,
};

/// What the local knows about this place and the way ahead.
fn clue(run: &RunState) -> &'static str {
    match (run.chapter, run.stage) {
        (0, 0) => "「那黑泥沾不得。我采的草药只碰着一点，转眼就蔫了。走路看着脚下。」",
        (0, 1) => "「风向变了。哪儿的竹叶倒着，哪儿就藏着东西。看叶子，别看路。」",
        (0, 2) => "「夜里水上有人喊你，先别应。喊三声还不见影子的，就不是人。」",
        (0, 3) => "「这里的灵阵听脚步认人。走稳些，别让妖气先替你们报了名。」",
        (1, 0) => {
            "「从客栈回来的路上，水边有人喊我小名。我娘走了十年，除了她，谁还会这么叫我？我一路跑回来，到这会儿手还是抖的。」"
        }
        (1, 1) => {
            "「前儿夜里，老周挑着担子走得好好的，忽然放下来，笑着就往水里走。要不是缆绳绊住他，人就没了。」"
        }
        (1, 2) => "「那扇深门本来闭得死死的，泉水一黑，它就睁了眼。眼下推不动，要等灵泉涨潮。」",
        (1, 3) => "「它每晚都等潮满了才开门喊人。它没有自己的声音，谁的好听，就借谁的。」",
        (2, 0) => "「这雾三天没散了。河灯从江心倒着漂进来，船家都说，是水底下有人牵线。」",
        (2, 1) => "「水红成这样，鱼都翻了肚。这渡口的大灯是给亡魂引路的，火苗一歪，魂就走错门。」",
        (2, 2) => "「那条船就是昨天夜里拖下去的，缆绳还拴在岸上呢。别往水边站。」",
        (2, 3) => {
            "「船都碎在这圈礁上。我天不亮就划出来找人，我的也碎了。过了栈桥就是蛟巢，我守了半天，没敢过去。」"
        }
        (3, 0) => "「井水河水都别沾。渴了就喝石缝里冒出来的那眼泉，眼下只剩它干净。」",
        (3, 1) => "「听我腰上这口铃。铃声一断，就是瘴气上来了，往亮处站。」",
        (3, 2) => "「镇上的门都是自家人钉的。水会敲门，敲得跟真人一模一样，开了门的，都没回来。」",
        (3, 3) => "「我在寺里守了二十年铃，没见过这样的井。夜里没风，我腰上这口铃自己响。」",
        (4, 0) => "「墙上那排镜子，是尚书府派人挂的。白天照照不妨，夜里别停在它跟前。」",
        (4, 1) => {
            "「国师搬进尚书府以后，里头的人一个接一个病好了。不咳了，不瘸了，也不认得我了。」"
        }
        (4, 2) => "「镜廊里别信脸，信火。真的烛火，照在地上是暖的。」",
        (4, 3) => "「我在这儿守了三天，那锅汤就没热过，城里也没出来过一个人。你们是头一拨。」",
        (5, 0) => "「从前山里的雷听鼓的。这些年鼓敲鼓的，它响它的，我敲了一辈子，管不住它了。」",
        (5, 1) => "「从前那头雷麟就锁在这儿。它吼起来，寨里人都说是发怒。我听了一辈子，它是疼。」",
        (5, 2) => "「今晚寨里祭雷神，外人也有一碗酒。喝了，就得说真话。」",
        (5, 3) => "「风、云、誓，雷鼓有三声。抢在鼓前头走的人，没有一个不迷路。」",
        (6, 0) => "「墙上有我的名字。别去找，找到了也别念出声。」",
        (6, 1) => "「小洲上有人等着。她不是水里长出来的，是跟着你们来的。」",
        (6, 2) => "「留也好，行也好，门后头都是同一条水。只看你出来的时候，还剩多少。」",
        (6, 3) => "「火堆边那块碑少了一行字，念的时候当心。」",
        (6, 4) => "「那些灯里的话，句句都是真的，只是说话的人不在这里。」",
        (6, 5) => "「又回来了？不奇怪。这座桥，我少说走过一百回。」",
        (6, 6) => "「面是热的，疼你也是真的，就是人不是她。吃完了，记得道一声谢。」",
        (6, 7) => {
            "「这圈红绳围了三百年，没让一个人被叫走。后来来了个穿官靴的，不信，一刀割断了它，往水里照了一眼。上岸的，就不是他了。」"
        }
        (6, 8) => "「绳子断的那天，我替人断后。人都走完了，有人在水里喊我的名字，喊得真像。」",
        (6, 9) => "「门关上以后，墙上的名字会淡掉，我的也会。别替我可惜，我站得够久了。」",
        _ => "「前头的事我也说不准。走一步，看一步。」",
    }
}

/// What a local can ask for, the most pressing first.
pub const ERRANDS: [NodeKind; 5] = [
    NodeKind::Puzzle,
    NodeKind::Story,
    NodeKind::Event,
    NodeKind::Rest,
    NodeKind::Market,
];

/// The most pressing thing left to do here.
pub fn route_commission_target(scene: &RunSceneState) -> Option<NodeKind> {
    ERRANDS.into_iter().find(|kind| {
        scene
            .markers
            .iter()
            .any(|marker| !marker.cleared && marker.kind == *kind)
    })
}

/// The name of the local here: the same face stands in the harbour at home and by the river.
pub fn guide_name(run: &RunState, map: MapKind) -> &'static str {
    match (run.chapter, run.stage) {
        (1, 1) => "晒鱼阿嫂",
        _ => page::name_of(guide_actor(map)),
    }
}

fn says(run: &RunState, map: MapKind, text: &str) -> Page {
    let (face, name) = (guide_actor(map), guide_name(run, map));
    Page::new(format!("@{face}={name} {text}"))
}

/// How the hero takes the errand, and how he does not.
pub fn answers(run: &RunState, target: NodeKind) -> [&'static str; 2] {
    match (run.chapter, run.stage, target) {
        (5, 2, NodeKind::Story) | (6, 2 | 4, NodeKind::Story) => {
            ["「我去听一听。」", "「不听了，赶路。」"]
        }
        (6, 6, NodeKind::Story) => ["「我去跟她说。」", "「我……再站一会儿。」"],
        (6, 9, NodeKind::Story) => ["「一路多谢你。」", "「我们走了。」"],
        (_, _, NodeKind::Rest) => ["「好，坐一坐再走。」", "「不坐了，赶路。」"],
        (_, _, NodeKind::Market) => ["「行，我去瞧瞧。」", "「改天吧。」"],
        (_, _, NodeKind::Puzzle) => ["「交给我。」", "「我只是问个路。」"],
        _ => ["「我去看看。」", "「我只是问个路。」"],
    }
}

/// What the local asks for here.
fn ask(run: &RunState, target: NodeKind) -> &'static str {
    match (run.chapter, run.stage, target) {
        (0, 0, NodeKind::Story) => "「那串黑泥印子，我没敢跟过去看。你带着剑，替我走一趟？」",
        (0, 0, NodeKind::Market) => {
            "「那货郎守了一晚上的摊，一件东西也没卖出去。你过去瞧瞧，买不买都随你。」"
        }
        (0, 1, NodeKind::Event) => {
            "「那边笼子里关着个东西，叫得人心里发毛。笼是我爹下的，他说天亮再收。你们顺路，替我看一眼？」"
        }
        (0, 1, NodeKind::Rest) => {
            "「过了桥有个草棚，是我爹夜里看笼子歇脚的，火快熄了。你们去烤一烤，替他添把柴。」"
        }
        (0, 2, NodeKind::Puzzle) => {
            "「我听见响动出来看，门就在背后合上了。月晶一暗，它连我也不认。你们替我把三枚都点亮。」"
        }
        (0, 2, NodeKind::Story) => {
            "「对岸那条船亮着灯，我喊过，没有人应。你们过去看看，船上的人还在不在。」"
        }
        (0, 2, NodeKind::Event) => {
            "「芦苇边的水里有点光，一闪一闪地往下沉。我走不开，你们去捞一捞？」"
        }
        (0, 3, NodeKind::Story) => {
            "「阵快灭了。我当年许的诺早已兑现，再点不着它了。它等的是新来的人。」"
        }
        (0, 3, NodeKind::Rest) => {
            "「水边那堆火是我生的。船工们刚醒，身上都是冷的，你们替我把火拨旺些。」"
        }
        (1, 0, NodeKind::Story) => {
            "「泉盆那边我不敢靠近，心里又放不下。你胆子大，替我过去瞧一眼。」"
        }
        (1, 0, NodeKind::Rest) => {
            "「茅屋前那堆火，有人替你们守着。去烤一烤，露水打湿的鞋最伤脚。」"
        }
        (1, 1, NodeKind::Event) => {
            "「桌子那边有个外乡人，坐了大半天也不走。我瞧着不放心，劳你过去问一声。」"
        }
        (1, 2, NodeKind::Story) => {
            "「石阶上有拖过人的印子，一路到供台那儿就断了。我守着阵，一步也走不开，劳你们去看看。」"
        }
        (1, 2, NodeKind::Market) => {
            "「台阶上头那个货郎，也不知是怎么进来的。你们过去瞧瞧，买不买东西都随你们。」"
        }
        (1, 3, NodeKind::Puzzle) => {
            "「地上那四块月盘，本是唤潮用的。我只见师父踩过一回，自己踩了半辈子，潮也没应过我。你们去试试。」"
        }
        (1, 3, NodeKind::Event) => {
            "「那边石碑旁有一盆灵泉，许久没人去看过了。你们替我看看，水还清不清。」"
        }
        (1, 3, NodeKind::Rest) => "「火我一直没让它熄。潮水还要一会儿才满，你们坐着等。」",
        (2, 0, NodeKind::Story) => {
            "「那边木台上的老船夫，守着一盏灯，三天没合过眼了。他不肯听我们的，你们去劝劝。」"
        }
        (2, 0, NodeKind::Event) => {
            "「雾里搁着一把红伞，伞边站着个人，一早上没挪过步。船家都不敢过去，怕是水里上来的。」"
        }
        (2, 0, NodeKind::Market) => "「货郎把摊子支在牌坊边上，一早上没开张。你去照顾照顾他。」",
        (2, 1, NodeKind::Puzzle) => {
            "「水边那三盏大灯，有一盏不对劲。我们不敢碰，怕惊了魂。你们替我看看，是哪一盏。」"
        }
        (2, 1, NodeKind::Event) => {
            "「柳树底下那位弹琴的姑娘，眼睛看不见，还天天替亡魂弹曲子。你去听一听，也陪她坐坐。」"
        }
        (2, 1, NodeKind::Rest) => {
            "「草棚里那堆火，是给守夜的人留的。今晚没人敢来守，你们去坐一坐，别叫它灭了。」"
        }
        (2, 2, NodeKind::Story) => {
            "「席子上那个小丫头，折了一晚上的灯，问她折给谁，她也不说。你们去陪陪她。」"
        }
        (2, 2, NodeKind::Market) => "「那货郎把船泊在栈桥边，说天亮就走。要买什么，趁早。」",
        (2, 3, NodeKind::Event) => "「石碑上那张渡符快给浪打掉了。我腿软，劳你去按一按。」",
        (2, 3, NodeKind::Rest) => {
            "「木楼底下那堆火是我生的，江上的人看得见它，就知道岸在哪边。你们过去歇一歇，替我把它添旺些。」"
        }
        (3, 0, NodeKind::Story) => {
            "「老医守在祠堂边上那间草屋门口，药方改了又改，等的就是那船药。消息劳你们去告诉他。我……开不了这个口。」"
        }
        (3, 1, NodeKind::Event) => {
            "「上月头一场雨那晚，佛前的石印自己裂了，右边的火跟着就绿了。我眼睛花了，劳你们瞧一眼，裂缝通到哪儿。」"
        }
        (3, 2, NodeKind::Rest) => {
            "「村里的井坏了以后，是我叫他们搬来镇上的。水上那间草棚留给逃出来的人烤火，劳你们过去添把柴，也歇歇脚。」"
        }
        (3, 3, NodeKind::Puzzle) => {
            "「这三口铃是从我们寺里借来的，次序错不得。老医把话写在布条上了，我看了一下午，没敢动手。」"
        }
        (3, 3, NodeKind::Story) => {
            "「老村正一个人守在井边，抱着他那本名册，站了一下午了。你们去陪陪他。」"
        }
        (3, 3, NodeKind::Rest) => "「药炉那边避风。忙了一天，你们也坐一坐。」",
        (4, 0, NodeKind::Story) => {
            "「码头上守车的那个，知道的比说的多。我一走近，他就跑。你们是生面孔，去问问。」"
        }
        (4, 0, NodeKind::Event) => "「告示牌那边今晚有点古怪。我不便露面，你替我去看一眼。」",
        (4, 0, NodeKind::Market) => {
            "「那个货郎，哪儿出事他就在哪儿。替我瞧瞧他卖些什么，买不买都随你。」"
        }
        (4, 1, NodeKind::Event) => {
            "「影壁旁停着三顶轿子，轿夫一个都不见。我在这府里挂过名，不好走近，你替我掀开帘子看一眼。」"
        }
        (4, 2, NodeKind::Puzzle) => {
            "「池边那三面镜子，有一面是假的。我替府里擦了三年镜子，手一碰它就起霜。你们带着剑，替我转开。」"
        }
        (4, 2, NodeKind::Story) => {
            "「库房没上锁。进去时是一个人，出来时也是一个人，只是未必还是那一个。你替我看仔细些。」"
        }
        (4, 2, NodeKind::Event) => {
            "「地上那面碎镜，我扫过三回，第二天又在原处。你去看看，里头是不是有人。」"
        }
        (4, 3, NodeKind::Event) => "「那位老镖头丢了镖，对着一碗汤发了半天呆。你们去问问他。」",
        (4, 3, NodeKind::Market) => "「货郎的摊子就支在亭子边上。箭都射到他脚边了，他也不收摊。」",
        (5, 0, NodeKind::Rest) => "「门边那堆火是给赶路人留的。坐一坐再走。过门不坐，山要见怪。」",
        (5, 0, NodeKind::Market) => {
            "「那边摆摊的是个外乡人，山上打着雷，他也敢来。去照顾照顾他的生意。」"
        }
        (5, 1, NodeKind::Story) => {
            "「铜柱那边，我答应过她爹不再踏进去。他就是从那儿上山的。你们陪她去看一眼。」"
        }
        (5, 1, NodeKind::Event) => {
            "「石板路前头断了半截。水边有点白的，蹲在那儿半天没动，不像我们山里的东西。你们去看看。」"
        }
        (5, 2, NodeKind::Story) => {
            "「祭司等了南瑶好些年。有些话我说不出口，你们到火边去，听她讲。」"
        }
        (5, 3, NodeKind::Puzzle) => {
            "「三面石鼓好些年没人敲齐过了。你们若敲得响，山上那头雷麟会听见。」"
        }
        (5, 3, NodeKind::Story) => "「石壁最末那一格，是她爹。你们陪她去，别让她一个人站着。」",
        (5, 3, NodeKind::Rest) => {
            "「棚子底下有堆火。雨里站久了，手会抖。你们去烤一烤，上山还要握剑。」"
        }
        (6, 0, NodeKind::Story) => {
            "「碑边那片水不太平，它想跟你们说话。去听一听，别让它说得太久。」"
        }
        (6, 0, NodeKind::Rest) => {
            "「那边有堆火，是前头走进来的人留下的。替我添把柴，也替他们暖一暖。」"
        }
        (6, 1, NodeKind::Event) => "「去看看她吧。在这种地方，肯等人的不多。」",
        (6, 2, NodeKind::Story) => "「前面有段旧事，是你们自己的。去听完它，别让水替你们讲。」",
        (6, 2, NodeKind::Event) => {
            "「小洲上的琴声，你们听见了吧？水里那东西也听了半天，一个音都没学会。去替我谢谢她。」"
        }
        (6, 2, NodeKind::Rest) => "「廊子尽头有堆火。坐一坐再走。这里的水，最怕有人不着急。」",
        (6, 3, NodeKind::Puzzle) => {
            "「台子边上三盏魂灯，有一盏是它点的，不是给活人照路的。劳你把它熄了。」"
        }
        (6, 3, NodeKind::Story) => {
            "「女娲娘娘像前的阵缺了一段。你们去看一看，先别急着拿自己去补。」"
        }
        (6, 3, NodeKind::Market) => "「那货郎跟了你们一路吧？去买点什么，他胆子没他说的那么大。」",
        (6, 4, NodeKind::Story) => {
            "「灯树底下有人在说话，你们认得的。去听一听，别顺着它们往下走。」"
        }
        (6, 4, NodeKind::Event) => "「石门旁那面镜子裂了。里头有个你，等你等了很久。」",
        (6, 5, NodeKind::Rest) => "「廊子尽头那堆火，还是上回那一堆。去歇口气，让鳞光先过去。」",
        (6, 6, NodeKind::Story) => "「去吧，她端着碗站了好一会儿了。」",
        (6, 6, NodeKind::Event) => "「桌边那个船工，你们救过他。去跟他说说话，他自己还不晓得。」",
        (6, 7, NodeKind::Rest) => "「火边坐一坐。再往前，就没有地方能坐了。」",
        (6, 7, NodeKind::Market) => "「那货郎说，这是最后一摊。你们去跟他道个别。」",
        (6, 8, NodeKind::Story) => "「石门边那面断镜，专照人心里最怕的事。你们去看一眼，别信它。」",
        (6, 8, NodeKind::Event) => "「满地的灯，只有一盏没点。你去看看，那是谁的。」",
        (6, 9, NodeKind::Story) => "「去吧，我只能送到这儿。门前那句话，你们四个自己说。」",
        (_, _, NodeKind::Puzzle) => {
            "「前头那件东西，谁也不敢碰。你若能把它弄明白，后来的人就能平平安安地过去。」"
        }
        (_, _, NodeKind::Story) => "「前头有件事，我看了很久，没看明白。你去看看。」",
        (_, _, NodeKind::Event) => {
            "「路上出了件怪事，我走不开。劳你去看一眼，是真是假，总要有个人知道。」"
        }
        (_, _, NodeKind::Rest) => "「前头有处避风的火堆，替我添把柴，也歇一歇脚。」",
        _ => "「摆摊的那位是我老相识，好些天没他的信了。替我去看看，买不买东西都随你。」",
    }
}

/// The local knows something and asks for something.
pub fn request(run: &RunState, map: MapKind, target: NodeKind) -> Vec<Page> {
    vec![says(run, map, clue(run)), says(run, map, ask(run, target))]
}

/// What the local says when there is nothing to ask for, or no need to ask again.
pub fn small_talk(run: &RunState, map: MapKind) -> Vec<Page> {
    let dream = matches!(map, MapKind::FinalSanctum | MapKind::DreamWaterway);
    let then = if run.is_route_commission_completed() {
        if dream {
            "「多亏了你们。影子记性好，往后会绕着你们走。」"
        } else {
            "「多亏了你们。往后这一路，会有人替你们留心的。」"
        }
    } else if let Some(target) = run.errand_taken() {
        match target {
            NodeKind::Rest => "「火还没熄。歇口气再走。」",
            NodeKind::Market => "「他还没收摊，去瞧一眼吧。」",
            _ => "「那边你还没去过吧？不急，我就在这儿。」",
        }
    } else {
        "「没什么要劳烦你们的了。路上当心。」"
    };
    vec![says(run, map, clue(run)), says(run, map, then)]
}

/// How the local lets the party go when the errand is taken.
fn farewell(run: &RunState) -> &'static str {
    match (run.chapter, run.stage) {
        (0, 0) => "「那就拜托了。办妥了不必回来找我，雨大，别叫你婶婶等急了。」",
        (0, 1) => "「真去啊？那你们当心脚下，我爹下的笼子不止一个！」",
        (0, 2) => "「有劳了。晶石边上滑，踩稳了再伸手。」",
        (0, 3) => "「好。答应了的事，这里的水都听着呢。」",
        (1, 0) => "「那你当心些。水里要是有人喊你，别应它，喊我。」",
        (1, 1) => "「多谢你。缆绳绷着呢，当心脚下。」",
        (1, 2) => "「有劳。阵还亮着，你们就还有回来的路。」",
        (1, 3) => "「去吧。潮还没满，来得及。」",
        (2, 0) => "「辛苦你们。他耳朵背，凑近了说。」",
        (2, 1) => "「那就劳动你们了。走路轻些，这地方睡着的人多。」",
        (2, 2) => "「去吧。我在这儿看着缆绳，哪条船动了，我就喊。」",
        (2, 3) => "「多谢，多谢。船碎了不要紧，你们别碎在这儿。」",
        (3, 0) => "「难为你们了。他要是骂人，就说是我叫你们去的。」",
        (3, 1) => "「那我就站在这儿。铃响着，你们只管放心去看。」",
        (3, 2) => "「难为你们了。火别叫它灭了，夜里还有人要摸着亮过来。」",
        (3, 3) => "「有劳。我替你们听着，哪一声不对，我就喊。」",
        (4, 0) => "「有劳。办妥了别回头找我，我没见过你。该给的，少不了你的。」",
        (4, 1) => "「小心些。真出了事，我救不了你，只能替你记着名字。」",
        (4, 2) => "「多谢。里头要是有人冲你笑，别笑回去。」",
        (4, 3) => "「去吧。走路贴着山壁，那些箭不认得人。」",
        (5, 0) => "「去吧。山看得见。」",
        (5, 1) => "「多谢。南瑶要是不说话，你们也别劝，陪着就好。」",
        (5, 2) => "「去吧。酒给你们留着。」",
        (5, 3) => "「雷再响，也别跑。它听得出谁心虚。」",
        (6, 0) => "「去吧。办妥了不必回来，灯自己会亮给我看。」",
        (6, 1) => "「她等的就是你们。路我替你们看着。」",
        (6, 2) => "「走慢些。这条水道里，走得快的，都走回了原处。」",
        (6, 3) => "「有劳。碑上少的那一行，但愿不用你们来添。」",
        (6, 4) => "「听见自己的名字，先想一想，是谁在喊。」",
        (6, 5) => "「歇好了再走。下回见面，但愿是在桥那头。」",
        (6, 6) => "「不急。这里的天，要等你们坐够了才亮。」",
        (6, 7) => "「多谢。前头那扇门等了三百年，不差这一会儿。」",
        (6, 8) => "「怕也不要紧。怕着走过去的人，我见过不少。」",
        (6, 9) => "「那就……一路平安。这句话，我好些年没机会说了。」",
        _ => "「那就拜托了。办妥了不必回来找我，消息传得比脚快。」",
    }
}

pub fn parting(run: &RunState, map: MapKind, accepted: bool) -> Page {
    let line = if accepted {
        farewell(run)
    } else {
        "「不碍事，路就在那头。几时改了主意，再来找我。」"
    };
    says(run, map, line)
}

pub fn reward(map: MapKind) -> Effect {
    match map {
        MapKind::Village | MapKind::Bamboo | MapKind::Cave | MapKind::MoonEchoCorridor => {
            Effect::HealPct(12)
        }
        MapKind::RiverTown | MapKind::RiverReedBed => Effect::GainGold(25),
        MapKind::PlagueVillage | MapKind::PlagueShrinePath => Effect::GainPotions(1),
        MapKind::Capital | MapKind::CapitalMansion | MapKind::MansionMirrorGallery => {
            Effect::GainGold(35)
        }
        MapKind::SouthernRoad | MapKind::ThunderDrumPath => Effect::RestoreMpPct(25),
        MapKind::FinalSanctum | MapKind::DreamWaterway => {
            Effect::Bundle(&[Effect::HealPct(8), Effect::RestoreMpPct(20)])
        }
    }
}

/// The local is somewhere else when the errand is done, so the thanks find their own way.
fn thanks_line(run: &RunState) -> &'static str {
    match (run.chapter, run.stage) {
        (0, 0) => "石阶上搁着一只竹篮，里头是捣好的草药，拿油纸盖着，一点没淋湿。你给伤口换了药。",
        (0, 1) => "头顶的竹枝一晃，掉下来一小把嫩草药，拿草茎扎着。嚼烂了敷上，伤口就不疼了。",
        (0, 2) => "身边的水光亮了一亮，像有人在你肩上轻轻一点。伤口不疼了。",
        (0, 3) => "一缕药香不知从哪儿飘过来，在你身边绕了一圈。再看手背，伤口已经收了口。",
        (1, 0) => "路边的石头上搁着一把洗净的草药，还带着露水。你嚼碎了敷上，凉丝丝的。",
        (1, 1) => "不知是谁把一串铜钱挂在了你的剑柄上，绳结打得很利落，是船家的手法。",
        (1, 2) => "水里的月亮晃了晃，一圈凉意从脚底漫上来。等它退下去，伤口也不疼了。",
        (1, 3) => "泉水溅上手背，是温的。手上的口子当着你的面，一点一点合上了。",
        (2, 0) => "雾里抛过来一样东西，正落在你怀里。解开绳结，是一把铜钱，还沾着江水。",
        (2, 1) => "一只小竹篮顺着水漂到你脚边，里头没有灯，只有一把铜钱。",
        (2, 2) => "剑鞘忽然一沉。不知什么时候，上头多了一串铜钱，拿渔线缠得结结实实。",
        (2, 3) => "浪头退下去，礁石缝里露出一小堆铜钱，拿船钉压着，怕水冲走。",
        (3, 0) => "你的行囊里多了一瓶灵药，瓶身上贴着半张旧药方。",
        (3, 1) => "身后铃响了一声。你回头，路边多了一瓶灵药，瓶底还是温的。",
        (3, 2) => "水上漂过来一只木盆，里头稳稳当当坐着一瓶灵药。推盆的人没有露面。",
        (3, 3) => "哪儿的铃轻轻碰了一下。你低头，脚边多了一瓶灵药，塞子是新削的。",
        (4, 0) => "袖子忽然一沉。你低头一摸，是一只不认得的钱袋；再抬头，谁也没在看你。",
        (4, 1) => "脚边咚的一声，落下一只钱袋。四下里看，一个人影也没有。",
        (4, 2) => "廊柱后头伸出一只手，把一小包铜钱搁在地上，又缩了回去。",
        (4, 3) => "嗖的一声，一支箭掉在你脚前。箭头是拔掉了的，箭杆上绑着一只钱袋。",
        (5, 0) => "远处有人敲了三下鼓，不紧不慢。你乱掉的灵息跟着它，一点一点找回了拍子。",
        (5, 1) => "脚下的石头轻轻震了几下，是有人隔着山在敲。震到第三下，胸口那股乱气就顺了。",
        (5, 2) => "寨子那头有人唱起来，调子很老，词一句也听不懂。听着听着，气息就匀了。",
        (5, 3) => "雷声从坡顶滚下来，到你头上却放轻了。它过去以后，散掉的灵力都回来了。",
        (6, 0) => "一点微光落在你肩上，凉凉的，过一会儿才暖起来。你知道是谁给的。",
        (6, 1) => "水面上漂过来一盏小灯，绕着你转了一圈，灭了。身上却比刚才暖。",
        (6, 2) => "有一阵子，水声全停了。等它再响起来，肩上的酸痛已经不见了。",
        (6, 3) => "前头亮起一点光，不远不近，领着你走了十来步。它灭的时候，你一点也不累了。",
        (6, 4) => "谁也没有碰那些灯，它们却一齐朝你这边偏了偏。你身上暖了起来。",
        (6, 5) => "廊下那堆火跳了一跳，热气一路跟着你，脚底轻了许多。",
        (6, 6) => "桌上不知谁斟了一碗热茶。你喝下去，从喉咙一直暖到脚底。",
        (6, 7) => "有人在你背后轻轻推了一把。你回头，只看见一点光，正慢慢散开。",
        (6, 8) => "满地的小灯里，有一盏忽然亮了些。你不认得上头的名字，胸口却是一热。",
        (6, 9) => "身后远远地又传来那句话：一路平安。你握剑的手，忽然就稳了。",
        _ => "不知是谁在你肩上轻轻拍了一下。你回头，没有看见人，身上却轻快了许多。",
    }
}

/// Everything that is said here about these errands.
#[cfg(test)]
pub fn spoken(run: &RunState, errands: &[NodeKind]) -> Vec<&'static str> {
    let asked = errands.iter().map(|errand| ask(run, *errand));
    let always = [clue(run), farewell(run), thanks_line(run)];
    always.into_iter().chain(asked).collect()
}

/// Settles the errand if this was what it asked for. An errand is rewarded once.
pub fn thanks(
    stats: &mut PlayerStats,
    run: &mut RunState,
    map: MapKind,
    kind: NodeKind,
) -> Option<Page> {
    if !run.complete_route_commission(kind) {
        return None;
    }
    // nothing an errand gives is left to chance
    let mut gains = narrative::apply_effect(reward(map), stats, run, &mut Rng::default());
    gains.push(Gain::Favour(1));
    Some(Page::new(thanks_line(run)).with(gains))
}
