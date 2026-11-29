use crate::test::{
    t_bullet::bullet,
    t_pickup::pickup_config::{TPickUpConfig, 类型},
};
use godot::{
    classes::{AnimatedSprite2D, CharacterBody2D, ICharacterBody2D, Input, Timer},
    global::maxf,
    prelude::*,
};
use std::{f64::consts::PI, mem};

#[derive(GodotClass)]
#[class(base=CharacterBody2D)]
pub struct TPlayer {
    #[export]
    移动速度: f64,
    #[export]
    身体动画精灵: OnEditor<Gd<AnimatedSprite2D>>,
    #[export]
    特效动画精灵: OnEditor<Gd<AnimatedSprite2D>>,
    #[export]
    射击冷却计时器: OnEditor<Gd<Timer>>,

    #[export]
    子弹场景: OnEditor<Gd<PackedScene>>,
    #[export]
    最大生命值: f64,
    #[export]
    受击无敌时间: f64,

    pub 当前生命值: f64,
    剩余无敌时间: f64,
    是否死亡: bool,
    开火间隔: f64,

    螺旋射击开火倍率: f64,
    螺旋角度: f32,
    螺旋步长: f64,

    当前形态: 形态,
    当前射击模式: 射击模式,
    BUFF: Vec<Buff>,
    过期buff列表: Vec<Buff>,

    移动方向: Vector2,
    面朝方向: Vector2,
    射击方向: Vector2,

    base: Base<CharacterBody2D>,
}

#[derive(Debug, Clone, Copy)]
enum 形态 {
    普通(),
    强化(f64),
}

#[derive(Debug, Clone, Copy)]
enum 射击模式 {
    普通射击(),
    螺旋射击(f64),
}

#[derive(Debug, Clone, Copy)]
enum Buff {
    移速强化 { 持续时间: f64, 数值: f64 },
}

const 普通动画: [&str; 4] = ["上", "下", "左", "右"];
const 强化动画: [&str; 4] = ["上_ex", "下_ex", "左_ex", "右_ex"];

#[godot_api]
impl ICharacterBody2D for TPlayer {
    fn init(base: Base<CharacterBody2D>) -> Self {
        Self {
            移动速度: 120.0f64,
            移动方向: Vector2 { x: 0f32, y: 0f32 },
            面朝方向: Vector2 { x: 0f32, y: 0f32 },
            射击方向: Vector2 { x: 0f32, y: 0f32 },

            子弹场景: OnEditor::default(),
            最大生命值: 5f64,
            受击无敌时间: 0.5f64,

            当前生命值: 0f64,
            剩余无敌时间: 0f64,
            是否死亡: false,

            开火间隔: 0.18f64,
            螺旋射击开火倍率: 0.015f64,

            螺旋角度: 0f32,
            螺旋步长: PI / 12f64,

            当前形态: 形态::普通(),
            当前射击模式: 射击模式::普通射击(),
            BUFF: Vec::new(),
            过期buff列表: Vec::new(),

            身体动画精灵: OnEditor::default(),
            特效动画精灵: OnEditor::default(),
            射击冷却计时器: OnEditor::default(),
            base,
        }
    }

    fn ready(&mut self) {
        let 当前开火时间间隔 = self.获取当前开火时间间隔();

        self.当前生命值 = self.最大生命值;
        self.射击冷却计时器.set_one_shot(true);
        self.射击冷却计时器.set_wait_time(当前开火时间间隔);

        self.更新动画();
        self.更新浮游炮效果();

        self.base_mut().add_to_group("玩家");
    }

    fn process(&mut self, _delta: f64) {
        self.更新动画();
    }

    fn physics_process(&mut self, delta: f64) {
        self.更新道具持续时间(delta);
        self.更新Buff(delta);
        self._更新无敌时间(delta);

        if self.是否死亡 == true {
            return;
        }

        self.移动控制();
        self.射击控制();
    }
}

#[godot_api]
impl TPlayer {
    #[signal]
    fn 生命值变化(当前生命值: f64);

    fn _更新无敌时间(&mut self, delta: f64) {
        if self.剩余无敌时间 <= 0f64 {
            return;
        }

        self.剩余无敌时间 = maxf(self.剩余无敌时间 - delta, 0f64);
        self._受击闪烁();

        if self.剩余无敌时间 > 0f64 {
            return;
        }
    }

    fn _受击闪烁(&mut self) {
        if self.剩余无敌时间 > 0f64 && self.剩余无敌时间 < 1f64 {
            let 闪烁 = (self.剩余无敌时间 * 10f64) as i32 % 2i32 == 0i32;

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

    fn _开启无敌(&mut self) {
        self.剩余无敌时间 = maxf(self.受击无敌时间, 0f64);
    }

    fn _死亡(&mut self) {
        self.是否死亡 = true;
        self.base_mut().set_velocity(Vector2::ZERO);
        self.剩余无敌时间 = 0f64;
        self.射击冷却计时器.stop();
        self.特效动画精灵.hide();
        self.特效动画精灵.stop();
    }

    pub fn 应用伤害(&mut self, v: f64) -> bool {
        if self.是否死亡 == true {
            return false;
        }

        if !v.is_finite() || v < 0f64 {
            return false;
        }

        if self.剩余无敌时间 > 0f64 {
            return false;
        }

        self.当前生命值 = maxf(self.当前生命值 - v, 0f64);
        if self.当前生命值 <= 0f64 {
            self._死亡();
        } else {
            self._开启无敌();
        }

        let 当前生命值 = self.当前生命值;
        self.signals().生命值变化().emit(当前生命值);
        true
    }

    pub fn 获取当前生命值(&self) -> f64 {
        self.当前生命值
    }

    fn 更新道具持续时间(&mut self, delta: f64) {
        match &mut self.当前形态 {
            形态::普通() => {}
            形态::强化(x) => {
                *x -= delta;

                if *x < 0f64 {
                    self.当前形态 = 形态::普通();
                    self.更新浮游炮效果();
                }
            }
        };

        match &mut self.当前射击模式 {
            射击模式::普通射击() => {}
            射击模式::螺旋射击(x) => {
                *x -= delta;

                if *x < 0f64 {
                    self.当前射击模式 = 射击模式::普通射击()
                }
            }
        };
    }

    fn 更新Buff(&mut self, delta: f64) {
        self.BUFF.retain_mut(|buff| match buff {
            Buff::移速强化 { 持续时间, .. } => {
                *持续时间 -= delta;

                if *持续时间 <= 0.0 {
                    self.过期buff列表.push(*buff);
                    false
                } else {
                    true
                }
            }
        });
        let 过期列表: Vec<Buff> = mem::take(&mut self.过期buff列表);

        for buff in 过期列表 {
            self.移除Buff效果(buff);
        }
    }

    fn 应用Buff效果(&mut self, buff: Buff) {
        match buff {
            Buff::移速强化 { 数值, .. } => {
                self.移动速度 += 数值;
            }
        }
    }

    fn 移除Buff效果(&mut self, buff: Buff) {
        match buff {
            Buff::移速强化 { 数值, .. } => {
                self.移动速度 -= 数值;
            }
        }
    }

    pub fn 应用道具(&mut self, p: Gd<TPickUpConfig>) {
        let (道具类型, 持续时间, 移速数值) = {
            let 道具 = p.bind();
            (
                道具.道具类型,
                道具.__godot_get_持续时间(),
                道具.__godot_get_移速数值(),
            )
        };

        match 道具类型 {
            类型::强化射速 => {
                self.当前形态 = 形态::强化(持续时间);
                self.更新浮游炮效果();
                godot_print!("拾取道具: 强化射速 | 持续时间: {}", 持续时间);
            }

            类型::强化移速 => {
                let buff = Buff::移速强化 {
                    持续时间,
                    数值: 移速数值,
                };
                self.BUFF.push(buff);
                self.应用Buff效果(buff);
                godot_print!("拾取道具: 强化移速 | 持续时间: {}", 持续时间);
            }

            类型::螺旋射击 => {
                self.当前射击模式 = 射击模式::螺旋射击(持续时间);
                godot_print!("拾取道具: 开始螺旋射击 | 持续时间: {}", 持续时间);
            }
        }
    }

    fn 更新浮游炮效果(&mut self) {
        match self.当前形态 {
            形态::普通() => {
                self.特效动画精灵.hide();
                self.特效动画精灵.stop();
            }
            形态::强化(_) => {
                self.特效动画精灵.show();
                self.特效动画精灵.set_animation("default");
                self.特效动画精灵.play();
            }
        }
    }

    fn 更新朝向(&mut self, 面朝方向: Vector2, 射击方向: Vector2) {
        match self.当前射击模式 {
            射击模式::普通射击() => {
                if 射击方向 != Vector2::ZERO {
                    self.面朝方向 = 射击方向;
                }
            }
            射击模式::螺旋射击(_) => self.面朝方向 = 面朝方向,
        }
    }

    fn 尝试射击(&mut self, 射击输入: Vector2) {
        if !self.射击冷却计时器.is_stopped() {
            return;
        }

        let 射击方向: Vector2 = 射击输入.normalized_or_zero();
        let 射击成功 = self.开火(射击方向);
        let 射击间隔 = self.获取当前开火时间间隔();

        if 射击成功 {
            self.射击冷却计时器.set_wait_time(射击间隔);
            self.射击冷却计时器.start();
        }
    }

    fn 开火(&mut self, d: Vector2) -> bool {
        self.生成子弹(d)
    }

    fn 生成子弹(&mut self, 方向: Vector2) -> bool {
        let Some(mut 当前场景) = self
            .base()
            .get_tree_or_null()
            .and_then(|场景树| 场景树.get_current_scene())
            .filter(|场景| 场景.is_inside_tree() && !场景.is_queued_for_deletion())
        else {
            return false;
        };

        let Some(节点) = self.子弹场景.instantiate() else {
            godot_error!("无法实例化子弹场景：{}", self.子弹场景.get_path());
            return false;
        };

        let mut 子弹 = match 节点.try_cast::<bullet::TBullet>() {
            Ok(子弹) => 子弹,
            Err(节点) => {
                节点.free();
                godot_error!("子弹场景的根节点应为 TBullet：{}", self.子弹场景.get_path());
                return false;
            }
        };
        let 初始位置 = self.base().get_global_position();
        子弹.set_as_top_level(true);
        子弹.set_position(初始位置);
        子弹.bind_mut().new(方向, 初始位置);
        子弹.bind_mut().Hide();
        当前场景.add_child(&子弹);

        return true;
    }

    fn 尝试螺旋射击(&mut self) {
        if !matches!(self.当前射击模式, 射击模式::螺旋射击(_)) {
            return;
        }
        if !self.射击冷却计时器.is_stopped() {
            return;
        }

        self.螺旋角度 += self.螺旋步长 as f32;
        if self.螺旋角度 >= std::f32::consts::TAU {
            self.螺旋角度 -= std::f32::consts::TAU;
        }

        let 方向 = Vector2::from_angle(self.螺旋角度);

        let 成功 = self.生成子弹(方向) && self.生成子弹(-方向);

        let 开火间隔 = self.螺旋射击开火倍率;
        if 成功 {
            self.射击冷却计时器.set_wait_time(开火间隔);
            self.射击冷却计时器.start();
        }
    }

    fn 获取有效射速倍率(&self) -> f64 {
        match self.当前形态 {
            形态::普通() => 1.0f64,
            形态::强化(_) => 2.0f64,
        }
    }

    fn 计算有效开火间隔(&self) -> f64 {
        let 射速倍率 = self.获取有效射速倍率();
        if 射速倍率 <= 0.0 {
            return self.开火间隔;
        }
        maxf(self.开火间隔 / 射速倍率, 0.01)
    }

    fn 获取当前开火时间间隔(&self) -> f64 {
        self.计算有效开火间隔()
    }

    fn 移动控制(&mut self) {
        let 移动输入 = Input::singleton().get_vector("左", "右", "上", "下");

        let 速度 = self.移动速度 as f32;
        self.移动方向 = 移动输入;

        self.base_mut().set_velocity(移动输入 * 速度);
        self.base_mut().move_and_slide();
    }

    fn 射击控制(&mut self) {
        match self.当前射击模式 {
            射击模式::普通射击() => {
                let 射击输入 =
                    Input::singleton().get_vector("射击左", "射击右", "射击上", "射击下");
                if 射击输入 != Vector2::ZERO {
                    self.射击方向 = 射击输入;
                    self.尝试射击(射击输入);
                }
            }
            射击模式::螺旋射击(_) => {
                self.尝试螺旋射击();
            }
        }
    }

    fn 更新动画(&mut self) {
        if self.移动方向 != Vector2::ZERO {
            self.面朝方向 = self.移动方向;
        }
        self.更新朝向(self.面朝方向, self.射击方向);

        let 动画名称: &str = self.判断动画方向(self.面朝方向);
        if 动画名称.is_empty() {
            return;
        }

        self.身体动画精灵.set_animation(动画名称);
        self.身体动画精灵.play();
    }

    fn 判断动画方向(&mut self, direction: Vector2) -> &'static str {
        let 动画名称数组: [&str; 4];
        match self.当前形态 {
            形态::普通() => {
                动画名称数组 = 普通动画;
            }
            形态::强化(_) => {
                动画名称数组 = 强化动画;
            }
        }

        if direction.x.abs() > direction.y.abs() {
            if direction.x > 0f32 {
                return 动画名称数组[3];
            } else {
                return 动画名称数组[2];
            };
        }
        if direction.y > 0f32 {
            return 动画名称数组[1];
        }
        动画名称数组[0]
    }
}
