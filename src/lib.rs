use std::fmt::{Debug, Display};
use std::ops::{Add, Mul};

pub struct Matrix<T> {
    height: usize,
    width: usize,
    arr: Box<[T]>,
}

impl<T: Default + Copy> Matrix<T> {
    pub fn square(size: usize) -> Matrix<T> {
        Matrix {
            height: size,
            width: size,
            arr: vec![T::default(); size * size].into_boxed_slice(),
        }
    }

    pub fn try_from_vec(vec: Vec<T>, height: usize, width: usize) -> Result<Matrix<T>, ()> {
        if vec.len() != height * width {
            return Err(());
        }
        Ok(Matrix {
            height: height,
            width: width,
            arr: vec.into_boxed_slice(),
        })
    }

    pub fn can_multiply(self: &Self, m: &Matrix<T>) -> bool {
        self.width == m.height
    }
}

impl<T: Display> Display for Matrix<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[")?;
        for i in 0..self.height {
            if i != 0 {
                write!(f, "\n")?
            };
            for j in 0..self.width {
                if j != 0 || i != 0 {
                    write!(f, " ")?
                };
                write!(f, "{}", self.arr[i * self.height + j])?;
            }
        }
        write!(f, "]\n")?;

        Ok(())
    }
}

impl<T: Debug> Debug for Matrix<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Matrix").field("arr", &self.arr).finish()
    }
}

impl<T: Default + Copy + Add<T, Output = T> + Mul<T, Output = T>> Mul<Matrix<T>> for Matrix<T> {
    type Output = Result<Matrix<T>, ()>;

    fn mul(self, rhs: Matrix<T>) -> Self::Output {
        if self.can_multiply(&rhs) {
            Ok(simple_multiply(&self, &rhs))
        } else {
            Err(())
        }
    }
}

fn simple_multiply<T>(a: &Matrix<T>, b: &Matrix<T>) -> Matrix<T>
where
    T: Copy + Default + Add<T, Output = T> + Mul<T, Output = T>,
{
    let ah = a.height;
    let aw = a.width;
    let bh = b.height;
    let bw = b.width;

    let mut c_vec: Vec<T> = Vec::with_capacity(ah * bw);

    for i in 0..ah {
        let start = i * aw;
        let a_line = a.arr[start..(start + aw)].to_vec();
        for j in 0..bw {
            let mut sum = T::default();
            for k in 0..bh {
                sum = sum + (b.arr[j + (k * bw)] * a_line[k]);
            }

            c_vec.push(sum);
        }
    }

    Matrix::try_from_vec(c_vec, ah, bw).unwrap()
}
