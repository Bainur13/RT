use crate::maths::tuples::*;
use std::ops;

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    rows: i32,
    cols: i32,
    data: Vec<f32>,
}

#[derive(Debug)]
pub enum InverseError {
    UnableToInverse,
}

impl ops::Mul for &Matrix {
    type Output = Matrix;

    fn mul(self, other: &Matrix) -> Matrix {
        assert!(
            self.cols == other.rows,
            "Le nombre de colonnes de la première matrice doit être égal au nombre de lignes de la seconde matrice"
        );
        let mut result_data = vec![0.; (self.rows * other.cols) as usize];

        for i in 0..self.rows {
            for j in 0..other.cols {
                let mut sum = 0.;
                for k in 0..self.cols {
                    sum += self.get(i, k) * other.get(k, j);
                }
                result_data[(i * other.cols + j) as usize] = sum;
            }
        }
        Matrix {
            rows: self.rows,
            cols: self.cols,
            data: result_data,
        }
    }
}

impl ops::Mul<&Tuple> for &Matrix {
    type Output = Tuple;

    fn mul(self, tuple: &Tuple) -> Tuple {
        Tuple {
            x: self.get(0, 0) * tuple.x
                + self.get(0, 1) * tuple.y
                + self.get(0, 2) * tuple.z
                + self.get(0, 3) * tuple.w,
            y: self.get(1, 0) * tuple.x
                + self.get(1, 1) * tuple.y
                + self.get(1, 2) * tuple.z
                + self.get(1, 3) * tuple.w,
            z: self.get(2, 0) * tuple.x
                + self.get(2, 1) * tuple.y
                + self.get(2, 2) * tuple.z
                + self.get(2, 3) * tuple.w,
            w: self.get(3, 0) * tuple.x
                + self.get(3, 1) * tuple.y
                + self.get(3, 2) * tuple.z
                + self.get(3, 3) * tuple.w,
        }
    }
}

impl Matrix {
    pub fn new(rows: i32, cols: i32, data: Vec<f32>) -> Self {
        assert_eq!(
            rows * cols,
            data.len() as i32,
            "Les dimensions ne correspondent pas aux données !"
        );
        Matrix { rows, cols, data }
    }

    pub fn get(&self, row: i32, col: i32) -> f32 {
        assert!(row < self.rows && col < self.cols, "Index hors limite !");
        self.data[(row * self.cols + col) as usize]
    }

    pub fn identity() -> Self {
        Matrix {
            rows: 4,
            cols: 4,
            data: [
                1.0, 0., 0., 0., 0., 1.0, 0., 0., 0., 0., 1.0, 0., 0., 0., 0., 1.0,
            ]
            .to_vec(),
        }
    }

    pub fn transpose(&self) -> Self {
        let mut new_data = vec![0.; (self.rows * self.cols) as usize];

        for i in 0..self.rows {
            for j in 0..self.cols {
                new_data[(i * self.cols + j) as usize] = self.data[(j * self.cols + i) as usize];
            }
        }

        Matrix {
            rows: self.rows,
            cols: self.cols,
            data: new_data,
        }
    }

    pub fn submat(&self, row: usize, col: usize) -> Self {
        let mut new_data = vec![0.; ((self.rows - 1) * (self.cols - 1)) as usize];

        let mut l = 0;
        for i in 0..self.rows as usize {
            if i == row {
                continue;
            }
            let mut k = 0;
            for j in 0..self.cols as usize {
                if j == col {
                    continue;
                }
                new_data[l * (self.cols as usize - 1) + k] = self.get(i as i32, j as i32);
                k += 1;
            }
            l += 1;
        }

        Matrix {
            rows: self.rows - 1,
            cols: self.cols - 1,
            data: new_data,
        }
    }

    fn minor(&self, row: usize, col: usize) -> f32 {
        assert!(
            self.rows == 3 && self.cols == 3,
            "Invalid size of matrice for minor"
        );
        assert!(row < 3 && col < 3, "Invalid size for minor");
        self.submat(row, col).determinant()
    }

    fn cofactor(&self, row: usize, col: usize) -> f32 {
        match self.rows {
            3 => {
                if !(row + col).is_multiple_of(2) {
                    -self.minor(row, col)
                } else {
                    self.minor(row, col)
                }
            }
            4 => {
                let det = self.submat(row, col).determinant();

                if (row + col).is_multiple_of(2) {
                    det
                } else {
                    -det
                }
            }
            _ => panic!("Invalid size for cofactor"),
        }
    }

    pub fn determinant(&self) -> f32 {
        match self.rows {
            2 => self.get(0, 0) * self.get(1, 1) - self.get(0, 1) * self.get(1, 0),
            3..=4 => {
                let mut det = 0.;

                for i in 0..self.cols {
                    det += self.get(0, i) * self.cofactor(0, i as usize);
                }
                det
            }
            _ => panic!("Size of matrice incompatible with determinant computing"),
        }
    }

    pub fn try_inversion(&self) -> Self {
        if self.determinant() == 0. {
            return Matrix::identity();
        }
        let mut new_data = vec![0.; (self.rows * self.cols) as usize];
        let determinant = self.determinant();
        for i in 0..self.rows {
            for j in 0..self.cols {
                let c = self.cofactor(i as usize, j as usize);
                new_data[(j * self.cols + i) as usize] = c / determinant;
            }
        }
        Self {
            rows: self.rows,
            cols: self.cols,
            data: new_data,
        }
    }

    pub fn translation(x: f32, y: f32, z: f32) -> Self {
        Matrix::new(
            4,
            4,
            [
                1.0, 0., 0., x, 0., 1.0, 0., y, 0., 0., 1.0, z, 0., 0., 0., 1.0,
            ]
            .to_vec(),
        )
    }

    pub fn scaling(x: f32, y: f32, z: f32) -> Self {
        Matrix::new(
            4,
            4,
            [x, 0., 0., 0., 0., y, 0., 0., 0., 0., z, 0., 0., 0., 0., 1.0].to_vec(),
        )
    }

    pub fn rotation_x(rad: f32) -> Self {
        Matrix::new(
            4,
            4,
            [
                1.0,
                0.,
                0.,
                0.,
                0.,
                rad.cos(),
                -rad.sin(),
                0.,
                0.,
                rad.sin(),
                rad.cos(),
                0.,
                0.,
                0.,
                0.,
                1.0,
            ]
            .to_vec(),
        )
    }

    pub fn rotation_y(rad: f32) -> Self {
        Matrix::new(
            4,
            4,
            [
                rad.cos(),
                0.,
                rad.sin(),
                0.,
                0.,
                1.0,
                0.,
                0.,
                -rad.sin(),
                0.,
                rad.cos(),
                0.,
                0.,
                0.,
                0.,
                1.0,
            ]
            .to_vec(),
        )
    }

    pub fn rotation_z(rad: f32) -> Self {
        Matrix::new(
            4,
            4,
            [
                rad.cos(),
                -rad.sin(),
                0.,
                0.,
                rad.sin(),
                rad.cos(),
                0.,
                0.,
                0.,
                0.,
                1.0,
                0.,
                0.,
                0.,
                0.,
                1.0,
            ]
            .to_vec(),
        )
    }

    pub fn shearing(shear: Vec<f32>) -> Self {
        assert_eq!(shear.len(), 6, "Shear vector must have exactly 6 elements");

        Matrix::new(
            4,
            4,
            [
                1.0, shear[0], shear[1], 0., // shear[0]: X-Y, shear[1]: X-Z
                shear[2], 1.0, shear[3], 0., // shear[2]: Y-X, shear[3]: Y-Z
                shear[4], shear[5], 1.0, 0., // shear[4]: Z-X, shear[5]: Z-Y
                0., 0., 0., 1.0, // Homogeneous coordinate
            ]
            .to_vec(),
        )
    }
}
