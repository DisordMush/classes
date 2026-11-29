use crate::test::{t_global::event::EVENT_BUS, t_player::player::TPlayer};
use godot::{
    classes::{AcceptDialog, CanvasLayer, ICanvasLayer, Label, TextureRect},
    prelude::*,
    signal::ConnectHandle,
};
use signals2::{Connect1, Connect2, ScopedConnection};

#[derive(GodotClass)]
#[class(base=CanvasLayer)]
pub struct TGameHud {
    #[export]
    生命值标签: OnEditor<Gd<Label>>,
    #[export]
    时间条: OnEditor<Gd<TextureRect>>,
    #[export]
    弹窗: OnEditor<Gd<AcceptDialog>>,
    #[export]
    玩家: Option<Gd<TPlayer>>,

    时间条连接: Option<ScopedConnection>,
    显示弹窗连接: Option<ScopedConnection>,
    弹窗回调连接: Vec<ConnectHandle>,

    base: Base<CanvasLayer>,
}
const RESULT: [&str; 5] = [
    "你赢了",
    "你输了",
    "你成功坚持到了倒计时结束",
    "玩家生命值已归零",
    "结束游戏",
];

#[godot_api]
impl ICanvasLayer for TGameHud {
    fn init(base: Base<CanvasLayer>) -> Self {
        Self {
            生命值标签: OnEditor::default(),
            时间条: OnEditor::default(),
            弹窗: OnEditor::default(),
            玩家: None,

            时间条连接: None,
            显示弹窗连接: None,
            弹窗回调连接: Vec::new(),

            base,
        }
    }

    fn ready(&mut self) {
        self._初始化弹窗();
        self._启动hud();
        self._更新时间条();
    }

    fn exit_tree(&mut self) {
        self.时间条连接 = None;
        self.显示弹窗连接 = None;
        for 连接 in self.弹窗回调连接.drain(..) {
            if 连接.is_connected() {
                连接.disconnect();
            }
        }
        self.base_mut().request_ready();
    }
}

#[godot_api]
impl TGameHud {
    fn _启动hud(&mut self) {
        if let Some(玩家) = self.玩家.as_ref().filter(|玩家| 玩家.is_instance_valid()) {
            let 当前生命值 = 玩家.bind().获取当前生命值();
            self._更新剩余生命值标签(当前生命值);
        }
    }

    fn _更新时间条(&mut self) {
        let 时间条ID = self.时间条.instance_id();

        self.时间条连接 = Some(
            EVENT_BUS
                .时间条缩放比例
                .connect(move |比例| {
                    if let Ok(mut 时间条) = Gd::<TextureRect>::try_from_instance_id(时间条ID)
                        && 时间条.is_inside_tree()
                        && !时间条.is_queued_for_deletion()
                    {
                        时间条.set_scale(Vector2 { x: 比例, y: 1.0 });
                    }
                })
                .scoped(),
        );
    }

    fn _初始化弹窗(&mut self) {
        self.弹窗.set_close_on_escape(false);
        self.弹窗.set_ok_button_text(RESULT[4]);
        self.弹窗.hide();

        let hud = self.to_gd();
        self.弹窗回调连接 = vec![
            self.弹窗
                .signals()
                .confirmed()
                .connect_other(&hud, Self::退出游戏),
            self.弹窗
                .signals()
                .close_requested()
                .connect_other(&hud, Self::退出游戏),
            self.弹窗
                .signals()
                .canceled()
                .connect_other(&hud, Self::退出游戏),
        ];

        let 弹窗ID = self.弹窗.instance_id();
        self.显示弹窗连接 = Some(
            EVENT_BUS
                .显示弹窗
                .connect(move |title, message| {
                    if let Ok(mut 弹窗) = Gd::<AcceptDialog>::try_from_instance_id(弹窗ID)
                        && 弹窗.is_inside_tree()
                        && !弹窗.is_queued_for_deletion()
                    {
                        弹窗.set_title(&title);
                        弹窗.set_text(&message);
                        弹窗.popup_centered();

                        if let Some(mut ok) = 弹窗.get_ok_button() {
                            ok.grab_focus();
                        }
                    }
                })
                .scoped(),
        );
    }

    #[func]
    fn _更新剩余生命值标签(&mut self, 当前生命值: f64) {
        if self.base().is_inside_tree() && self.生命值标签.is_instance_valid() {
            self.生命值标签
                .set_text(&format!("x{}", 当前生命值.max(0.0).ceil() as i32));
        }
    }

    #[func]
    fn 退出游戏(&mut self) {
        if let Some(mut 场景树) = self.base().get_tree_or_null() {
            场景树.quit();
        }
    }
}
