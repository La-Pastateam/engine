use std::ops::{Add, AddAssign, Div, Index, IndexMut, Mul, MulAssign, Neg, Sub};

// ── Constants ────────────────────────────────────────────────────────────────────

// ── Vector 2 ─────────────────────────────────────────────────────────────────

#[repr(C)]
#[derive(Copy, Clone, Debug)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32,
}

// ── Associated Functions ─────────────────────────────────────────────────────────────────

impl Vector2 {}

// ── Methods ─────────────────────────────────────────────────────────────────

impl Vector2 {
    pub fn magnitude(&self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn normalize(&self) -> Self {
        let magn = self.magnitude();
        if magn == 0.0 {
            Self { x: 0.0, y: 0.0 }
        } else {
            let inv = 1.0 / magn; // + opti
            Self {
                x: self.x * inv,
                y: self.y * inv,
            }
        }
    }
}

// ── Trait Implementations ─────────────────────────────────────────────────────────────────

impl Add<Vector2> for Vector2 {
    type Output = Vector2;
    fn add(self, rhs: Vector2) -> Vector2 {
        vec2(self.x + rhs.x, self.y + rhs.y)
    }
}

impl AddAssign<Vector2> for Vector2 {
    fn add_assign(&mut self, rhs: Vector2) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl Add<f32> for Vector2 {
    type Output = Vector2;
    fn add(self, rhs: f32) -> Vector2 {
        vec2(self.x + rhs, self.y + rhs)
    }
}

impl Mul<f32> for Vector2 {
    type Output = Vector2;
    fn mul(self, rhs: f32) -> Vector2 {
        vec2(self.x * rhs, self.y * rhs)
    }
}

impl MulAssign<f32> for Vector2 {
    fn mul_assign(&mut self, rhs: f32) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

impl MulAssign<Vector2> for Vector2 {
    fn mul_assign(&mut self, rhs: Vector2) {
        self.x *= rhs.x;
        self.y *= rhs.y;
    }
}

pub const fn vec2(x: f32, y: f32) -> Vector2 {
    Vector2 { x, y }
}
