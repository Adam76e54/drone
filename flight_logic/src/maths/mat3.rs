use core::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};
use crate::maths::vec3::Vec3;
use crate::maths::quat::Quat;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat3 {
    // m[column][row] 
    pub m: [[f32; 3]; 3],
}

impl Mat3 {
    pub const IDENTITY: Self = Self {
        m: [
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        ],
    };

    pub const ZERO: Self = Self {
        m: [
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
        ],
    };

    pub const fn new(m: [[f32; 3]; 3]) -> Self {
        Self { m }
    }

    // NOTE: these "impl Into<Vec3>" parameter types are saying "a type that has this trait implemented" 
    // so we can pass both Vec3 and [f32; 3] to this function. 
    // It might actually be better to just use [f32; 3] but I'm using it for the education.
    pub fn from_cols(
        col0: impl Into<Vec3>,
        col1: impl Into<Vec3>,
        col2: impl Into<Vec3>,
    ) -> Self {
        let c0 = col0.into();
        let c1 = col1.into();
        let c2 = col2.into();
        
        Self {
            m: [
                c0.to_array(),
                c1.to_array(),
                c2.to_array(),
            ],
        }
    }

    pub fn row(&self, index: usize) -> Vec3 {
        Vec3::new(self.m[0][index], self.m[1][index], self.m[2][index])
    }

    pub fn col(&self, index: usize) -> Vec3 {
        Vec3::from(self.m[index])
    }

}

impl Add for Mat3 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let mut result = Self::ZERO;
        for i in 0..3 {
            for j in 0..3 {
                result.m[i][j] = self.m[i][j] + rhs.m[i][j];
            }
        }
        result
    }
}

impl Add<f32> for Mat3 {
    type Output = Self;

    fn add(self, rhs: f32) -> Self::Output {
        let mut result = Self::ZERO;
        for i in 0..3 {
            for j in 0..3 {
                result.m[i][j] = self.m[i][j] + rhs;
            }
        }
        result
    }
}

impl Add<Mat3> for f32 {
    type Output = Mat3;

    fn add(self, rhs: Mat3) -> Self::Output {
        rhs + self // reuse the Mat3 + f32 implementation
    }
}

impl AddAssign for Mat3 {
    fn add_assign(&mut self, rhs: Self) {
        for i in 0..3 {
            for j in 0..3 {
                self.m[i][j] += rhs.m[i][j];
            }
        }
    }
}

impl AddAssign<f32> for Mat3 {
    fn add_assign(&mut self, rhs: f32) {
        for i in 0..3 {
            for j in 0..3 {
                self.m[i][j] += rhs;
            }
        }
    }
}

impl Sub for Mat3 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        let mut result = Self::ZERO;
        for i in 0..3 {
            for j in 0..3 {
                result.m[i][j] = self.m[i][j] - rhs.m[i][j];
            }
        }
        result
    }
}

impl Sub<f32> for Mat3 {
    type Output = Self;

    fn sub(self, rhs: f32) -> Self::Output {
        let mut result = Self::ZERO;
        for i in 0..3 {
            for j in 0..3 {
                result.m[i][j] = self.m[i][j] - rhs;
            }
        }
        result
    }
}

impl Neg for Mat3 {
    type Output = Self;

    fn neg(self) -> Self::Output {
        let mut result = Self::ZERO;
        for i in 0..3 {
            for j in 0..3 {
                result.m[i][j] = -self.m[i][j];
            }
        }
        result
    }
}

impl SubAssign for Mat3 {
    fn sub_assign(&mut self, rhs: Self) {
        for i in 0..3 {
            for j in 0..3 {
                self.m[i][j] -= rhs.m[i][j];
            }
        }
    }
}

impl SubAssign<f32> for Mat3 {
    fn sub_assign(&mut self, rhs: f32) {
        for i in 0..3 {
            for j in 0..3 {
                self.m[i][j] -= rhs;
            }
        }
    }
}

impl Div<f32> for Mat3 {
    type Output = Self;

    fn div(self, rhs: f32) -> Self::Output {
        let mut result = Self::ZERO;
        for i in 0..3 {
            for j in 0..3 {
                result.m[i][j] = self.m[i][j] / rhs;
            }
        }
        result
    }
}

impl DivAssign<f32> for Mat3 {
    fn div_assign(&mut self, rhs: f32) {
        for i in 0..3 {
            for j in 0..3 {
                self.m[i][j] /= rhs;
            }
        }
    }
}

impl Mul for Mat3 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        let c0 = self * rhs.col(0);
        let c1 = self * rhs.col(1);
        let c2 = self * rhs.col(2);
        Self::from_cols(c0, c1, c2)
    }
}

impl Mul<Vec3> for Mat3 {
    type Output = Vec3;

    fn mul(self, rhs: Vec3) -> Self::Output {
        let x = self.row(0).dot(rhs);
        let y = self.row(1).dot(rhs);
        let z = self.row(2).dot(rhs);

        Vec3::new(x,y,z)
    }
}

impl Mul<f32> for Mat3 {
    type Output = Self;

    fn mul(self, rhs: f32) -> Self::Output {
        let mut result = Self::ZERO;
        for i in 0..3 {
            for j in 0..3 {
                result.m[i][j] = self.m[i][j] * rhs;
            }
        }
        result
    }
}

impl MulAssign<f32> for Mat3 {
    fn mul_assign(&mut self, rhs: f32) {
        for i in 0..3 {
            for j in 0..3 {
                self.m[i][j] *= rhs;
            }
        }

        
    }
}

impl From<Quat> for Mat3 {
    fn from(quat: Quat) -> Self {
        let q0 = quat.s;
        let q1 = quat.v.x;
        let q2 = quat.v.y;
        let q3 = quat.v.z;

        // This is pulled from the derivation in "Visualizing Quaternions" by Andrew J. Hanson.
        // NOTE: m is [column][row], so each line below is one COLUMN of the matrix in the book.
        Self {
            m: [
                [1.0 - 2.0 * (q2 * q2 + q3 * q3), 2.0 * (q1 * q2 + q0 * q3), 2.0 * (q1 * q3 - q0 * q2)],
                [2.0 * (q1 * q2 - q0 * q3), 1.0 - 2.0 * (q1 * q1 + q3 * q3), 2.0 * (q2 * q3 + q0 * q1)],
                [2.0 * (q1 * q3 + q0 * q2), 2.0 * (q2 * q3 - q0 * q1), 1.0 - 2.0 * (q1 * q1 + q2 * q2)],
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::maths::consts::QUARTER_TAU;

    fn assert_close(a: Vec3, b: Vec3) {
        assert!((a - b).length() < 1e-5, "{a:?} != {b:?}");
    }

    #[test]
    fn quarter_turn_about_z_sends_x_to_y() {
        let q = Quat::from_angle(QUARTER_TAU, Vec3::UNIT_Z);
        assert_close(Mat3::from(q) * Vec3::UNIT_X, Vec3::UNIT_Y);
    }

    #[test]
    fn matrix_and_quaternion_rotate_the_same_way() {
        let axis = Vec3::new(1.0, -2.0, 0.5).normalize();
        for step in -8..=8 {
            let q = Quat::from_angle(step as f32 * 0.4, axis);
            for v in [Vec3::UNIT_X, Vec3::UNIT_Y, Vec3::UNIT_Z, Vec3::new(0.3, 2.0, -1.0)] {
                assert_close(q.to_matrix() * v, v.rotate(q));
            }
        }
    }
}
