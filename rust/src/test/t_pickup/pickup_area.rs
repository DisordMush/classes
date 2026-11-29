use crate::test::{t_pickup::pickup_config::TPickUpConfig, t_player::player::TPlayer};
use godot::{
    classes::{Area2D, IArea2D, Sprite2D, Timer},
    prelude::*,
};

#[derive(GodotClass)]
#[class(base=Area2D)]
pub struct TPickuPArea {
    #[export]
    道具配置: Option<Gd<TPickUpConfig>>,

    #[export]
    精灵图: OnEditor<Gd<Sprite2D>>,
    #[export]
    计时器: OnEditor<Gd<Timer>>,

    信号已连接: bool,
    base: Base<Area2D>,
}

#[godot_api]
impl IArea2D for TPickuPArea {
    fn init(base: Base<Area2D>) -> Self {
        Self {
            道具配置: None,

            精灵图: OnEditor::default(),
            计时器: OnEditor::default(),

            信号已连接: false,
            base,
        }
    }

    fn ready(&mut self) {
        if !self.信号已连接 {
            self.signals().body_entered().connect_self(Self::_节点进入);
            let s = self.to_gd();
            self.计时器
                .signals()
                .timeout()
                .connect_other(&s, Self::_计时器结束);
            self.信号已连接 = true;
        }

        self.计时器.set_one_shot(true);
        self.计时器.stop();

        let Some(道具) = &self.道具配置 else {
            return;
        };
        let 持续时间 = 道具.bind().__godot_get_持续时间();
        if 持续时间.is_finite() && 持续时间 > 0.0 {
            self.计时器.set_wait_time(持续时间);
            self.计时器.start();
        } else if !持续时间.is_finite() {
            godot_error!("道具配置的持续时间无效：{}", 道具.get_path());
        }

        self.应用道具图标();
    }

    fn physics_process(&mut self, _delta: f64) {
        let 剩余时间 = self.计时器.get_time_left();

        if 剩余时间 > 0f64 && 剩余时间 < 1f64 {
            let 闪烁 = (剩余时间 * 10f64) as i32 % 2i32 == 0i32;

            self.base_mut().set_modulate(Color {
                r: 1f32,
                g: 1f32,
                b: 1f32,
                a: if 闪烁 { 1f32 } else { 0.5f32 },
            });
        } else {
            self.base_mut().set_modulate(Color::WHITE);
        }
    }
}

#[godot_api]
impl TPickuPArea {
    fn _节点进入(&mut self, body: Gd<Node2D>) {
        if self.base().is_queued_for_deletion() {
            return;
        }
        let Some(道具) = &self.道具配置 else {
            return;
        };

        let Ok(mut 玩家) = body.try_cast::<TPlayer>() else {
            return;
        };

        if 玩家.is_queued_for_deletion() {
            return;
        }
        let 道具 = 道具.clone();
        self.base_mut().queue_free();
        玩家.bind_mut().应用道具(道具);
    }

    fn _计时器结束(&mut self) {
        self.base_mut().queue_free();
    }

    fn 应用道具图标(&mut self) {
        let Some(道具) = &self.道具配置 else {
            return;
        };

        let 图标纹理 = 道具.bind().__godot_get_图标纹理();
        self.精灵图.set_texture(图标纹理.as_ref());
    }
}
