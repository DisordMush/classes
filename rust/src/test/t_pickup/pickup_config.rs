use godot::{
    classes::{Resource, Texture2D},
    prelude::*,
};

#[derive(GodotClass)]
#[class(base=Resource)]
pub struct TPickUpConfig {
    #[export_group(name = "基础信息")]
    #[export]
    pub 道具类型: 类型,
    #[export]
    显示名称: GString,
    #[export]
    掉落权重: f64,

    #[export_group(name = "显示资源")]
    #[export]
    图标纹理: Option<Gd<Texture2D>>,

    #[export_group(name = "Buff 效果")]
    #[export]
    持续时间: f64,
    #[export]
    移速数值: f64,
    #[export]
    射速倍率: f64,

    base: Base<Resource>,
}

#[derive(GodotConvert, Var, Export, Default, Clone, Copy)]
#[godot(via=i64)]
pub enum 类型 {
    #[default]
    强化射速 = 1,
    强化移速 = 2,
    螺旋射击 = 3,
}

#[godot_api]
impl IResource for TPickUpConfig {
    fn init(base: Base<Resource>) -> Self {
        Self {
            道具类型: 类型::强化射速,
            显示名称: "".to_gstring(),
            掉落权重: 0f64,

            图标纹理: None,

            持续时间: 5f64,
            移速数值: 25f64,
            射速倍率: 1f64,

            base,
        }
    }
}
