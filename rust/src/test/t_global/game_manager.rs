use crate::test::{
    t_enemy::{enemy::TEnemy, enemy_config::TEnemyConfig},
    t_global::event::EVENT_BUS,
    t_player::player::TPlayer,
};
use godot::{
    classes::{Marker2D, Node2D, Timer},
    global::{clampf, maxf, minf, push_warning, randi_range},
    prelude::*,
};
use signals2::{Emit1, Emit2};

#[derive(GodotClass)]
#[class(base=Node2D)]
struct TGameManager {
    #[export_group(name = "刷怪资源")]
    #[export]
    敌人场景: Option<Gd<PackedScene>>,
    #[export]
    敌人配置列表: Array<Option<Gd<TEnemyConfig>>>,

    #[export_group(name = "刷怪节奏")]
    #[export]
    初始刷怪数量: i32,
    #[export]
    计时器每次生成敌人数量: i32,
    #[export]
    初始刷新间隔: f64,
    #[export]
    最小刷新间隔: f64,
    #[export]
    最大存活敌人数: i32,

    #[export_group(name = "节点引用")]
    #[export]
    玩家: OnEditor<Gd<TPlayer>>,
    #[export]
    敌人容器: OnEditor<Gd<Node2D>>,
    #[export]
    刷新点容器: OnEditor<Gd<Node2D>>,
    #[export]
    刷怪计时器: OnEditor<Gd<Timer>>,

    #[export]
    关卡时长: f64,

    刷新点缓存: Vec<Gd<Marker2D>>,
    敌人配置缓存: Vec<Gd<TEnemyConfig>>,

    关卡剩余时间: f64,
    是否进入结算状态: bool,

    base: Base<Node2D>,
}
const RESULT: [&str; 5] = [
    "你赢了",
    "你输了",
    "你成功坚持到了倒计时结束",
    "玩家生命值已归零",
    "结束游戏",
];

#[godot_api]
impl INode2D for TGameManager {
    fn init(base: Base<Node2D>) -> Self {
        Self {
            敌人场景: None,
            敌人配置列表: Array::new(),

            初始刷怪数量: 1i32,
            计时器每次生成敌人数量: 1i32,
            初始刷新间隔: 1.5f64,
            最小刷新间隔: 0.6f64,
            最大存活敌人数: 12i32,

            玩家: OnEditor::default(),
            敌人容器: OnEditor::default(),
            刷新点容器: OnEditor::default(),
            刷怪计时器: OnEditor::default(),

            刷新点缓存: Vec::new(),
            敌人配置缓存: Vec::new(),

            关卡时长: 60f64,
            关卡剩余时间: 60f64,
            是否进入结算状态: false,

            base,
        }
    }

    fn ready(&mut self) {
        self.关卡剩余时间 = self.关卡时长;
        self._缓存敌人配置();
        self._缓存敌人刷新点();
        if self.敌人场景.is_some() {
            self._配置刷怪计时器();
            self.生成初始敌人();
            self.启动刷怪计时器();
        } else if !self.敌人配置缓存.is_empty() {
            godot_warn!("已配置敌人列表，缺少刷怪使用的敌人场景");
        }
    }

    fn physics_process(&mut self, delta: f64) {
        self._更新倒计时(delta);
        self.检查游戏结果();

        if !self.是否进入结算状态 {
            self._更新刷怪间隔();
        }
    }

    fn exit_tree(&mut self) {
        if self.是否进入结算状态
            && let Some(mut 场景树) = self.base().get_tree_or_null()
        {
            场景树.set_pause(false);
        }
    }
}

#[godot_api]
impl TGameManager {
    fn 结束游戏(&mut self) {
        if self.刷怪计时器.is_instance_valid() {
            self.刷怪计时器.stop();
        }

        self.base_mut().get_tree().set_pause(true);
    }

    fn _更新倒计时(&mut self, delta: f64) {
        self.关卡剩余时间 = maxf(self.关卡剩余时间 - delta, 0f64);
        self._传递时间条缩放();
    }

    fn 检查游戏结果(&mut self) {
        if self.是否进入结算状态 {
            return;
        }

        let (标题, 内容) = if self.关卡剩余时间 <= 0.0 {
            (RESULT[0], RESULT[2])
        } else if self
            ._获取玩家当前生命数()
            .is_some_and(|生命值| 生命值 <= 0.0)
        {
            (RESULT[1], RESULT[3])
        } else {
            return;
        };
        self.是否进入结算状态 = true;
        self.结束游戏();
        EVENT_BUS.显示弹窗.emit(标题.to_string(), 内容.to_string());
    }

    fn _获取玩家当前生命数(&self) -> Option<f64> {
        if !self.玩家.is_instance_valid() || !self.玩家.is_inside_tree() {
            return None;
        }
        Some(self.玩家.bind().获取当前生命值())
    }

    fn _传递时间条缩放(&self) {
        let 缩放比例 = if self.关卡时长 > 0.0 {
            clampf(self.关卡剩余时间 / self.关卡时长, 0.0, 1.0)
        } else {
            0.0
        };
        EVENT_BUS.时间条缩放比例.emit(缩放比例 as f32);
    }

    fn _缓存敌人刷新点(&mut self) {
        self.刷新点缓存.clear();

        for child in self.刷新点容器.get_children().iter_shared() {
            if let Ok(刷新点) = child.try_cast::<Marker2D>() {
                self.刷新点缓存.push(刷新点);
            }
        }

        if self.刷新点缓存.is_empty() {
            push_warning(&["未配备可用的Maker2D刷新点".to_variant()]);
        }
    }

    fn _缓存敌人配置(&mut self) {
        self.敌人配置缓存.clear();

        for 敌人配置 in self.敌人配置列表.iter_shared().flatten() {
            self.敌人配置缓存.push(敌人配置);
        }

        if self.敌人场景.is_some() && self.敌人配置缓存.is_empty() {
            push_warning(&["未配备可用的敌人配置".to_variant()]);
        }
    }

    fn _配置刷怪计时器(&mut self) {
        self.刷怪计时器.set_one_shot(false);

        let 当前刷怪间隔 = self._获取当前刷怪间隔();
        self.刷怪计时器.set_wait_time(当前刷怪间隔);

        let 回调 = self.base().callable("_刷怪计时器超时");
        if !self.刷怪计时器.is_connected("timeout", &回调) {
            self.刷怪计时器.connect("timeout", &回调);
        }
    }

    fn _更新刷怪间隔(&mut self) {
        if !self.刷怪计时器.is_instance_valid() || self.刷怪计时器.is_queued_for_deletion()
        {
            return;
        }

        let 当前间隔 = self._获取当前刷怪间隔();

        if self.刷怪计时器.get_wait_time() == 当前间隔 {
            return;
        }

        self.刷怪计时器.set_wait_time(当前间隔);
        if self.刷怪计时器.is_stopped() {
            return;
        }
        if self.刷怪计时器.get_time_left() <= 当前间隔 {
            return;
        }

        self.刷怪计时器.set_wait_time(当前间隔);
        self.刷怪计时器.start();
    }

    fn _获取当前刷怪间隔(&self) -> f64 {
        let 开始间隔 = maxf(self.初始刷新间隔, 0.1f64);
        let 结束间隔 = minf(maxf(self.最小刷新间隔, 0.1f64), 开始间隔);

        if self.关卡时长 <= 0f64 {
            return 结束间隔;
        }

        let 难度比例 = clampf(self.关卡剩余时间 / self.关卡时长, 0f64, 1f64);

        return 开始间隔 + (结束间隔 - 开始间隔) * 难度比例;
    }

    fn 生成初始敌人(&mut self) {
        for _ in 0..self.初始刷怪数量 {
            if !self._尝试生成敌人() {
                break;
            }
        }
    }

    fn 启动刷怪计时器(&mut self) {
        if !self._刷怪系统是否就绪() {
            return;
        }

        self.刷怪计时器.start();
    }

    #[func]
    fn _刷怪计时器超时(&mut self) {
        for _ in 0..self.计时器每次生成敌人数量 {
            if !self._尝试生成敌人() {
                break;
            }
        }
    }

    fn _尝试生成敌人(&mut self) -> bool {
        if !self._刷怪系统是否就绪() {
            return false;
        }

        if self._获取存活敌人数() >= self.最大存活敌人数 {
            return false;
        }

        let Some(出生点) = self._随机选择出生点() else {
            return false;
        };

        let Some(敌人配置) = self._随机选择敌人配置() else {
            return false;
        };

        let Some(敌人场景) = &self.敌人场景 else {
            return false;
        };
        let Some(节点) = 敌人场景.instantiate() else {
            godot_error!("无法实例化敌人场景：{}", 敌人场景.get_path());
            return false;
        };
        let mut 敌人实例 = match 节点.try_cast::<TEnemy>() {
            Ok(敌人实例) => 敌人实例,
            Err(节点) => {
                节点.free();
                godot_error!("敌人场景的根节点应为 TEnemy：{}", 敌人场景.get_path());
                return false;
            }
        };

        敌人实例.set_position(self.敌人容器.to_local(出生点.get_global_position()));
        敌人实例.bind_mut().启动(敌人配置, (*self.玩家).clone());
        self.敌人容器.add_child(&敌人实例);

        true
    }

    fn _随机选择出生点(&mut self) -> Option<Gd<Marker2D>> {
        self.刷新点缓存.retain(|刷新点| {
            刷新点.is_instance_valid()
                && 刷新点.is_inside_tree()
                && !刷新点.is_queued_for_deletion()
        });
        if self.刷新点缓存.is_empty() {
            return None;
        }

        let 最大索引 = self.刷新点缓存.len() as i64 - 1;
        let 随机索引 = randi_range(0i64, 最大索引) as usize;

        Some(self.刷新点缓存[随机索引].clone())
    }

    fn _随机选择敌人配置(&mut self) -> Option<Gd<TEnemyConfig>> {
        if self.敌人配置缓存.is_empty() {
            return None;
        }

        let 最大索引 = self.敌人配置缓存.len() as i64 - 1;
        let 随机索引 = randi_range(0i64, 最大索引) as usize;

        Some(self.敌人配置缓存[随机索引].clone())
    }

    fn _刷怪系统是否就绪(&self) -> bool {
        !self.是否进入结算状态
            && self.敌人场景.is_some()
            && !self.刷新点缓存.is_empty()
            && !self.敌人配置缓存.is_empty()
            && self.玩家.is_instance_valid()
            && self.玩家.is_inside_tree()
            && !self.玩家.is_queued_for_deletion()
            && self.敌人容器.is_instance_valid()
            && self.敌人容器.is_inside_tree()
            && !self.敌人容器.is_queued_for_deletion()
    }

    fn _获取存活敌人数(&self) -> i32 {
        let mut 人数 = 0i32;

        for child in self.敌人容器.get_children().iter_shared() {
            if child.try_cast::<TEnemy>().is_ok() {
                人数 += 1;
            }
        }

        人数
    }
}
