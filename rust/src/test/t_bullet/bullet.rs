use godot::{
    classes::{Area2D, IArea2D},
    prelude::*,
};

#[derive(GodotClass)]
#[class(base=Area2D)]
pub struct TBullet {
    #[export]
    pub 子弹飞行速度: f64,
    #[export]
    pub 最大存活时间: f64,

    pub 当前飞行方向: Vector2,
    pub 剩余存活时间: f64,

    pub 初始位置: Vector2,

    base: Base<Area2D>,
}

#[godot_api]
impl IArea2D for TBullet {
    fn init(base: Base<Area2D>) -> Self {
        Self {
            子弹飞行速度: 320f64,
            最大存活时间: 2f64,
            当前飞行方向: Vector2 { x: 0f32, y: 0f32 },
            剩余存活时间: 0f64,

            初始位置: Vector2::ZERO,
            base,
        }
    }

    fn ready(&mut self) {
        self.剩余存活时间 = self.最大存活时间;

        let x = self.base().callable("_命中区域");
        if !self.base().is_connected("area_entered", &x) {
            self.base_mut().connect("area_entered", &x);
        }

        let y = self.base().callable("_命中物体");
        if !self.base().is_connected("body_entered", &y) {
            self.base_mut().connect("body_entered", &y);
        }
    }

    fn physics_process(&mut self, delta: f64) {
        let 当前位置 = self.base().get_global_position();
        let 下一帧位置 = 当前位置 + self.当前飞行方向 * self.子弹飞行速度 as f32 * delta as f32;

        //self.检查越界(当前位置, 下一帧位置);
        if Vector2::distance_to(self.初始位置, 当前位置) > 6f32 && !self.base().is_visible()
        {
            self.base_mut().show();
        }

        self.base_mut().set_global_position(下一帧位置);

        self.检查存活时间(delta);
    }
}

#[godot_api]
impl TBullet {
    #[func]
    pub fn new(&mut self, direction: Vector2, init_position: Vector2) {
        self.当前飞行方向 = direction.normalized_or_zero();
        self.初始位置 = init_position;

        self.base_mut().set_rotation(direction.angle());
    }

    pub fn Hide(&mut self) {
        self.base_mut().hide();
    }

    #[func]
    fn _命中物体(&mut self, _body: Gd<Node2D>) {
        self.base_mut().queue_free();
    }

    #[func]
    fn _命中区域(&mut self, _area: Gd<Area2D>) {
        if _area.try_cast::<TBullet>().is_ok() {
            return;
        }
        self.base_mut().queue_free();
    }

    fn 检查存活时间(&mut self, delta: f64) {
        self.剩余存活时间 -= delta;
        if self.剩余存活时间 <= 0f64 {
            self.base_mut().queue_free();
        }
    }

    // fn 检查越界(&mut self, from: Vector2, to: Vector2) -> bool {
    //     let Some(mut 参数): Option<Gd<PhysicsRayQueryParameters2D>> =
    //         PhysicsRayQueryParameters2D::create(from, to)
    //     else {
    //         return false;
    //     };
    //     参数.set_collide_with_areas(true);
    //     参数.set_collide_with_bodies(false);

    //     let Some(世界) = self.base().get_world_2d() else {
    //         return false;
    //     };
    //     let Some(mut 空间) = 世界.get_direct_space_state() else {
    //         return false;
    //     };

    //     let 结果 = 空间.intersect_ray(&参数);

    //     if 结果.is_empty() {
    //         return false;
    //     }

    //     return !结果.is_empty();
    // }
}
