use crate::test::t_pickup::pickup_config::TPickUpConfig;
use godot::{
    classes::{Resource, SpriteFrames},
    prelude::*,
};

#[derive(GodotClass)]
#[class(base=Resource)]
pub struct TEnemyConfig {
    #[export_group(name = "基础信息")]
    #[export]
    类型: 敌人类型,
    #[export]
    显示名称: GString,

    #[export_group(name = "基础数值")]
    #[export]
    最大生命值: f64,
    #[export]
    移动速度: f64,
    #[export]
    碰撞半径: f64,

    #[export_group(name = "动画资源")]
    #[export]
    帧动画: Option<Gd<SpriteFrames>>,
    #[export]
    移动动画名称: GString,
    #[export]
    死亡动画名称: GString,
    #[export]
    特效动画名称: GString,

    #[export_group(name = "死亡效果")]
    #[export]
    死亡时自爆: bool,
    #[export]
    爆炸伤害: f64,
    #[export]
    爆炸半径: f64,

    #[export_group(name = "掉落")]
    #[export]
    掉落概率: f64,
    #[export]
    掉落配置: Array<Option<Gd<TPickUpConfig>>>,

    base: Base<Resource>,
}
#[derive(GodotConvert, Clone, Copy, Var, Export, Default)]
#[godot(via=i64)]
pub enum 敌人类型 {
    #[default]
    基础 = 1,
    缓慢 = 2,
    快速 = 3,
    爆炸 = 4,
}

#[godot_api]
impl IResource for TEnemyConfig {
    fn init(base: Base<Resource>) -> Self {
        Self {
            类型: 敌人类型::基础,
            显示名称: "".to_gstring(),

            最大生命值: 1f64,
            移动速度: 120f64,
            碰撞半径: 10f64,

            帧动画: None,
            移动动画名称: "move".to_gstring(),
            死亡动画名称: "death".to_gstring(),
            特效动画名称: "爆炸".to_gstring(),

            死亡时自爆: false,
            爆炸伤害: 0f64,
            爆炸半径: 0f64,

            掉落概率: 0f64,
            掉落配置: Array::new(),
            base,
        }
    }
}
