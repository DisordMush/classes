use crate::test::{
    t_bullet::bullet::TBullet,
    t_enemy::enemy_config::TEnemyConfig,
    t_pickup::{pickup_area::TPickuPArea, pickup_config::TPickUpConfig},
    t_player::player::TPlayer,
};
use godot::{
    classes::{
        AnimatedSprite2D, Area2D, CharacterBody2D, CircleShape2D, CollisionShape2D,
        ICharacterBody2D, PhysicsShapeQueryParameters2D, SceneTree,
    },
    global::maxf,
    prelude::*,
};

#[derive(GodotClass)]
#[class(base=CharacterBody2D)]
pub struct TEnemy {
    #[export]
    动画节点: OnEditor<Gd<AnimatedSprite2D>>,
    #[export]
    碰撞节点: OnEditor<Gd<CollisionShape2D>>,

    #[export]
    伤害传感器: OnEditor<Gd<Area2D>>,
    #[export]
    伤害传感器碰撞区域: OnEditor<Gd<CollisionShape2D>>,
    #[export]
    爆炸传感器: OnEditor<Gd<Area2D>>,
    #[export]
    爆炸传感器碰撞区域: OnEditor<Gd<CollisionShape2D>>,

    #[export]
    配置: Option<Gd<TEnemyConfig>>,
    #[export]
    接触伤害: f64,
    #[export]
    伤害间隔: f64,
    #[export]
    受击闪烁时间: f64,

    #[export]
    道具场景: Option<Gd<PackedScene>>,

    默认子弹伤害: f64,
    目标玩家: Option<Gd<TPlayer>>,

    当前生命值: f64,
    是否死亡: bool,
    受击闪烁: bool,
    接触伤害冷却时间: f64,
    接触玩家: Option<Gd<TPlayer>>,
    受击闪烁剩余时间: f64,
    当前死亡阶段: 死亡阶段状态,
    当前死亡阶段动画名: GString,
    信号已连接: bool,

    base: Base<CharacterBody2D>,
}

#[derive(Default)]
pub enum 死亡阶段状态 {
    #[default]
    无,
    死亡,
    爆炸,
}

#[godot_api]
impl ICharacterBody2D for TEnemy {
    fn init(base: Base<CharacterBody2D>) -> Self {
        Self {
            动画节点: OnEditor::default(),
            碰撞节点: OnEditor::default(),

            伤害传感器: OnEditor::default(),
            爆炸传感器: OnEditor::default(),

            伤害传感器碰撞区域: OnEditor::default(),
            爆炸传感器碰撞区域: OnEditor::default(),

            配置: None,
            接触伤害: 1f64,
            伤害间隔: 0.5f64,
            受击闪烁时间: 0.16f64,

            道具场景: None,

            默认子弹伤害: 1f64,
            目标玩家: None,

            当前生命值: 1f64,
            是否死亡: false,
            受击闪烁: true,
            接触伤害冷却时间: 0f64,
            接触玩家: None,
            受击闪烁剩余时间: 0f64,
            当前死亡阶段: 死亡阶段状态::无,
            当前死亡阶段动画名: "death".to_gstring(),
            信号已连接: false,

            base,
        }
    }

    fn ready(&mut self) {
        godot_print!("随机数: {}", rand::random_range(0f32..1f32));

        if self.目标玩家.is_none() {
            let 场景树: Gd<SceneTree> = self.base().get_tree();
            if let Some(玩家节点) = 场景树.get_first_node_in_group("玩家") {
                self.目标玩家 = 玩家节点.try_cast::<TPlayer>().ok();
            }
        }

        if !self.是否死亡 {
            self.应用配置();
        }
        if self.信号已连接 {
            return;
        }

        let s = self.to_gd();
        self.伤害传感器
            .signals()
            .body_entered()
            .connect_other(&s, Self::_物体进入);
        self.伤害传感器
            .signals()
            .body_exited()
            .connect_other(&s, Self::_物体离开);
        self.伤害传感器
            .signals()
            .area_entered()
            .connect_other(&s, Self::_区域进入);

        self.动画节点
            .signals()
            .animation_finished()
            .connect_other(&s, Self::_动画播放完成);
        self.信号已连接 = true;
    }

    fn exit_tree(&mut self) {
        self.接触玩家 = None;
    }

    fn physics_process(&mut self, delta: f64) {
        self._更新接触伤害(delta);
        self.更新受击闪烁(delta);

        if self.是否死亡 == true {
            self.base_mut().set_velocity(Vector2::ZERO);
            return;
        }

        let Some(目标玩家) = self.目标玩家.as_ref().filter(|玩家| {
            玩家.is_instance_valid() && 玩家.is_inside_tree() && !玩家.is_queued_for_deletion()
        }) else {
            self.目标玩家 = None;
            self.base_mut().set_velocity(Vector2::ZERO);
            self.base_mut().move_and_slide();
            return;
        };
        let 到玩家的位移 = 目标玩家.get_global_position() - self.base().get_global_position();
        let 移动方向 = 到玩家的位移.normalized_or_zero();
        let 当前移动速度 = self._获取移动速度();

        self._更新朝向(移动方向);
        self.base_mut().set_velocity(移动方向 * 当前移动速度);
        self.base_mut().move_and_slide();
    }
}

#[godot_api]
impl TEnemy {
    #[func]
    fn _更新朝向(&mut self, direction: Vector2) {
        if direction.is_zero_approx() {
            return;
        }

        self.动画节点.set_flip_h(direction.x < 0f32);
    }

    fn _获取移动速度(&self) -> f32 {
        let Some(配置) = &self.配置 else {
            return 0f32;
        };

        配置.bind().__godot_get_移动速度() as f32
    }

    #[func]
    pub fn 启动(&mut self, config: Gd<TEnemyConfig>, player: Gd<TPlayer>) {
        self.配置 = Some(config);
        self.设置目标玩家(player);

        if self.base().is_node_ready() && !self.是否死亡 {
            self.应用配置();
        }
    }

    fn 应用配置(&mut self) {
        let Some(配置) = &self.配置 else {
            return;
        };

        let 配置数据 = 配置.bind();
        let 最大生命值 = 配置数据.__godot_get_最大生命值();
        let 碰撞半径 = 配置数据.__godot_get_碰撞半径();
        let 爆炸半径 = 配置数据.__godot_get_爆炸半径();
        let 帧动画 = 配置数据.__godot_get_帧动画();
        let 移动动画名 = 配置数据.__godot_get_移动动画名称().to_string_name();

        drop(配置数据);

        self.当前生命值 = 最大生命值;
        self._应用碰撞半径(碰撞半径);
        self._应用爆炸半径(爆炸半径);
        if let Some(帧动画) = 帧动画 {
            self.动画节点.set_sprite_frames(&帧动画);
            if 帧动画.has_animation(&移动动画名) {
                self.动画节点.play_ex().name(&移动动画名).done();
            } else {
                godot_warn!("敌人配置缺少移动动画：{}", 移动动画名);
            }
        }
    }

    fn _应用碰撞半径(&mut self, 碰撞半径: f64) {
        if let Some(碰撞形状) = self.碰撞节点.get_shape()
            && let Ok(mut 圆形碰撞) = 碰撞形状.try_cast::<CircleShape2D>()
        {
            圆形碰撞.set_radius(碰撞半径 as f32);
        }

        let Some(伤害形状) = self.伤害传感器碰撞区域.get_shape() else {
            return;
        };

        if let Ok(mut 伤害圆形区域) = 伤害形状.try_cast::<CircleShape2D>() {
            伤害圆形区域.set_radius(碰撞半径 as f32 + 4f32);
        }
    }

    fn _应用爆炸半径(&mut self, 爆炸半径: f64) {
        let Some(爆炸形状) = self.爆炸传感器碰撞区域.get_shape() else {
            return;
        };

        if let Ok(mut 圆形爆炸区域) = 爆炸形状.try_cast::<CircleShape2D>() {
            圆形爆炸区域.set_radius(maxf(爆炸半径, 0f64) as f32);
        }
    }

    fn 设置目标玩家(&mut self, player: Gd<TPlayer>) {
        self.目标玩家 = Some(player);
    }

    fn 应用伤害(&mut self, v: f64) -> bool {
        if self.是否死亡 == true {
            return false;
        }

        if v <= 0f64 {
            return false;
        }

        self.当前生命值 -= v;

        if self.当前生命值 <= 0f64 {
            self.死亡();
            return true;
        }

        self.开始受击闪烁();
        true
    }

    fn 死亡(&mut self) {
        if self.是否死亡 == true {
            return;
        }

        self.是否死亡 = true;
        self.base_mut().set_velocity(Vector2::ZERO);
        self.接触玩家 = None;
        self.受击闪烁剩余时间 = 0f64;
        self.受击闪烁 = false;
        self.base_mut().set_modulate(Color::WHITE);
        self.碰撞节点.set_deferred("disabled", &true.to_variant());
        self.伤害传感器碰撞区域
            .set_deferred("disabled", &true.to_variant());
        self.伤害传感器
            .set_deferred("monitoring", &false.to_variant());
        self.伤害传感器
            .set_deferred("monitorable", &false.to_variant());

        self.尝试掉落道具();
        self.开始死亡流程();
    }

    fn 开始死亡流程(&mut self) {
        let Some(配置) = &self.配置 else {
            self.base_mut().queue_free();
            return;
        };
        let 死亡动画名称 = 配置.bind().__godot_get_死亡动画名称();

        if self._播放死亡阶段动画(死亡动画名称, 死亡阶段状态::死亡) {
            return;
        }

        if self._是否播放爆炸流程() {
            // 爆炸伤害可能杀死另一只敌人，等当前伤害回调释放借用后再处理连锁爆炸。
            self.base_mut().call_deferred("_死亡动画结束后处理", &[]);
        } else {
            self.base_mut().queue_free();
        }
    }

    #[func]
    fn _死亡动画结束后处理(&mut self) {
        if !self.base().is_inside_tree() || self.base().is_queued_for_deletion() {
            return;
        }

        if self._是否播放爆炸流程() {
            self._开始爆炸流程();
            return;
        }

        self.base_mut().queue_free();
    }

    fn _开始爆炸流程(&mut self) {
        let Some(配置) = &self.配置 else {
            self.base_mut().queue_free();
            return;
        };
        let 特效动画名称 = 配置.bind().__godot_get_特效动画名称();

        self._尝试应用爆炸伤害();
        if self._播放死亡阶段动画(特效动画名称, 死亡阶段状态::爆炸) {
            return;
        }

        self.base_mut().queue_free();
    }

    fn _尝试应用爆炸伤害(&self) {
        let Some(配置) = &self.配置 else {
            return;
        };
        let mut 已受伤碰撞体ID表 = VarDictionary::new();

        let 配置数据 = 配置.bind();

        let 死亡时自爆: bool = 配置数据.__godot_get_死亡时自爆();
        let 爆炸伤害: f64 = 配置数据.__godot_get_爆炸伤害();
        let 爆炸半径: f64 = 配置数据.__godot_get_爆炸半径();
        drop(配置数据);

        if 死亡时自爆 == false {
            return;
        }
        if 爆炸伤害 <= 0f64 || 爆炸半径 <= 0f64 {
            return;
        }

        let Some(世界) = &self.base().get_world_2d() else {
            return;
        };
        let Some(mut 物理空间状态) = 世界.get_direct_space_state() else {
            return;
        };

        let mut 查询参数 = PhysicsShapeQueryParameters2D::new_gd();
        let Some(爆炸区域) = self.爆炸传感器碰撞区域.get_shape() else {
            return;
        };
        查询参数.set_shape(&爆炸区域);
        查询参数.set_transform(self.爆炸传感器碰撞区域.get_global_transform());
        查询参数.set_collision_mask(self.爆炸传感器.get_collision_mask());
        查询参数.set_collide_with_areas(false);
        查询参数.set_collide_with_bodies(true);
        查询参数.set_exclude(&array![self.base().get_rid()]);

        let 查询结果 = 物理空间状态.intersect_shape(&查询参数);
        if 查询结果.is_empty() {
            return;
        }

        for 结果 in 查询结果.iter_shared() {
            let Some(碰撞体) = 结果.get("collider") else {
                continue;
            };

            let Ok(物体) = 碰撞体.try_to::<Gd<Node2D>>() else {
                continue;
            };
            if !物体.is_instance_valid() || !物体.is_inside_tree() || 物体.is_queued_for_deletion()
            {
                continue;
            }

            let 碰撞体id: i64 = 物体.instance_id().to_i64();

            if 已受伤碰撞体ID表.contains_key(碰撞体id) {
                continue;
            }

            已受伤碰撞体ID表.set(碰撞体id, true);

            if let Ok(mut 玩家) = 碰撞体.try_to::<Gd<TPlayer>>() {
                玩家.bind_mut().应用伤害(爆炸伤害);
            } else if let Ok(mut 敌人) = 碰撞体.try_to::<Gd<TEnemy>>() {
                敌人.bind_mut().应用伤害(爆炸伤害);
            }
        }
    }

    fn 尝试掉落道具(&mut self) {
        let Some(道具配置) = self._选择掉落道具配置() else {
            return;
        };

        let 当前位置 = self.base().get_global_position();
        self.base_mut().call_deferred(
            "_生成掉落道具",
            &[道具配置.to_variant(), 当前位置.to_variant()],
        );
    }

    fn _选择掉落道具配置(&self) -> Option<Gd<TPickUpConfig>> {
        let Some(配置) = &self.配置 else {
            return None;
        };

        let 配置数据 = 配置.bind();
        let 掉落概率 = 配置数据.__godot_get_掉落概率();
        let 掉落配置表 = 配置数据.__godot_get_掉落配置();
        drop(配置数据);

        if !(0.0..=1.0).contains(&掉落概率) {
            godot_warn!("敌人掉落概率应在 0 到 1 之间：{}", 配置.get_path());
            return None;
        }
        if 掉落配置表.is_empty() || rand::random::<f64>() >= 掉落概率 {
            return None;
        }

        let mut 可掉落道具配置列表: Vec<Gd<TPickUpConfig>> = Vec::new();
        let mut 总权重: f64 = 0.0;

        for 道具配置 in 掉落配置表.iter_shared().flatten() {
            let 掉落权重: f64 = 道具配置.bind().__godot_get_掉落权重();

            if 掉落权重 <= 0.0 {
                continue;
            }

            可掉落道具配置列表.push(道具配置);
            总权重 += 掉落权重;
        }

        if 可掉落道具配置列表.is_empty() {
            return None;
        }
        if 总权重 <= 0.0 || !总权重.is_finite() {
            return None;
        }

        let 目标权重 = rand::random_range(0f64..总权重);
        let mut 累计权重 = 0f64;

        for 道具配置 in 可掉落道具配置列表 {
            累计权重 += 道具配置.bind().__godot_get_掉落权重();

            if 目标权重 <= 累计权重 {
                return Some(道具配置);
            }
        }

        None
    }

    #[func]
    fn _生成掉落道具(&mut self, 道具配置: Gd<TPickUpConfig>, 生成位置: Vector2) {
        if !self.base().is_inside_tree() {
            return;
        }
        let Some(mut 掉落物父节点) = self.base().get_parent() else {
            return;
        };
        if 掉落物父节点.is_queued_for_deletion() {
            return;
        }

        let Some(道具场景) = &self.道具场景 else {
            return;
        };

        let Some(节点) = 道具场景.instantiate() else {
            godot_error!("无法实例化掉落道具场景：{}", 道具场景.get_path());
            return;
        };
        let mut 道具实例 = match 节点.try_cast::<TPickuPArea>() {
            Ok(道具实例) => 道具实例,
            Err(节点) => {
                节点.free();
                godot_error!(
                    "掉落道具场景的根节点应为 TPickuPArea：{}",
                    道具场景.get_path()
                );
                return;
            }
        };

        道具实例.bind_mut().__godot_set_道具配置(Some(道具配置));
        掉落物父节点.add_child(&道具实例);
        道具实例.set_global_position(生成位置);
    }

    fn _是否播放爆炸流程(&self) -> bool {
        let Some(配置) = &self.配置 else {
            return false;
        };

        配置.bind().__godot_get_死亡时自爆()
    }

    fn _播放死亡阶段动画(
        &mut self, 动画名称: GString, 阶段: 死亡阶段状态
    ) -> bool {
        if 动画名称.is_empty() {
            return false;
        }
        let Some(帧动画) = self.动画节点.get_sprite_frames() else {
            return false;
        };
        let 动画名 = 动画名称.to_string_name();

        if !帧动画.has_animation(&动画名)
            || 帧动画.get_animation_loop(&动画名)
            || 帧动画.get_frame_count(&动画名) == 0
            || 帧动画.get_animation_speed(&动画名) <= 0.0
        {
            godot_warn!("敌人死亡流程无法播放完整的单次动画：{}", 动画名);
            return false;
        }

        self.当前死亡阶段 = 阶段;
        self.当前死亡阶段动画名 = 动画名称;
        self.动画节点.stop();
        self.动画节点.play_ex().name(&动画名).done();

        true
    }

    fn 开始受击闪烁(&mut self) {
        if self.受击闪烁 == false {
            return;
        }

        self.受击闪烁剩余时间 = self.受击闪烁时间;
    }

    fn 更新受击闪烁(&mut self, delta: f64) {
        if self.受击闪烁 == false {
            return;
        }

        if self.受击闪烁剩余时间 > 0f64 {
            let 闪烁 = (self.受击闪烁剩余时间 * 10f64) as i32 % 2i32 == 0i32;

            self.base_mut().set_modulate(Color {
                r: 1f32,
                g: 1f32,
                b: 1f32,
                a: if 闪烁 { 1f32 } else { 0.5f32 },
            });
        } else {
            self.base_mut().set_modulate(Color::WHITE);
        }

        self.受击闪烁剩余时间 = maxf(self.受击闪烁剩余时间 - delta, 0f64);
    }

    #[func]
    fn _物体进入(&mut self, body: Gd<Node2D>) {
        godot_print!("物体进入: {}", body.get_name());

        if self.是否死亡 == true {
            return;
        }

        if let Ok(player) = body.try_cast::<TPlayer>() {
            self.接触玩家 = Some(player);
            self.尝试造成接触伤害();
        }
    }

    fn 尝试造成接触伤害(&mut self) {
        let Some(玩家) = self.接触玩家.as_mut().filter(|玩家| {
            玩家.is_instance_valid() && 玩家.is_inside_tree() && !玩家.is_queued_for_deletion()
        }) else {
            self.接触玩家 = None;
            return;
        };
        玩家.bind_mut().应用伤害(self.接触伤害);

        self.接触伤害冷却时间 = self.伤害间隔;
    }

    #[func]
    fn _更新接触伤害(&mut self, delta: f64) {
        if self.接触伤害冷却时间 > 0f64 {
            self.接触伤害冷却时间 = maxf(self.接触伤害冷却时间 - delta, 0f64);
        }

        if self.接触玩家.is_none() {
            return;
        }

        if self.接触伤害冷却时间 > 0f64 {
            return;
        }

        self.尝试造成接触伤害();
    }

    #[func]
    fn _物体离开(&mut self, body: Gd<Node2D>) {
        if !body.is_instance_valid() {
            return;
        }
        godot_print!("物体离开: {}", body.get_name());
        if self.接触玩家.as_ref().is_some_and(|玩家| {
            玩家.is_instance_valid() && 玩家.instance_id() == body.instance_id()
        }) {
            self.接触玩家 = None;
        }
    }

    #[func]
    fn _区域进入(&mut self, area: Gd<Area2D>) {
        godot_print!("区域进入: {}", area.get_name());

        if self.是否死亡 == true {
            return;
        }

        if let Ok(mut 子弹) = area.try_cast::<TBullet>()
            && !子弹.is_queued_for_deletion()
        {
            if self.应用伤害(self.默认子弹伤害) {
                子弹.queue_free();
            };
        };
    }

    #[func]
    fn _动画播放完成(&mut self) {
        godot_print!("动画播放完成");

        if self.是否死亡 == false {
            return;
        }

        if self.动画节点.get_animation() != self.当前死亡阶段动画名.to_string_name() {
            return;
        }

        match self.当前死亡阶段 {
            死亡阶段状态::无 => {
                self.base_mut().queue_free();
            }
            死亡阶段状态::死亡 => {
                self._死亡动画结束后处理();
            }
            死亡阶段状态::爆炸 => {
                self.base_mut().queue_free();
            }
        }
    }
}
