//! Column-vector transforms. New operations are post-multiplied, like PoseStack.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix4f(pub [[f32; 4]; 4]);
impl Matrix4f {
    pub const fn identity() -> Self {
        Self([[1.,0.,0.,0.],[0.,1.,0.,0.],[0.,0.,1.,0.],[0.,0.,0.,1.]])
    }
    pub fn multiply(self, rhs: Self) -> Self {
        let mut out = [[0.;4];4];
        for (r,row) in out.iter_mut().enumerate() {
            for (c,value) in row.iter_mut().enumerate() {
                *value = (0..4).map(|k| self.0[r][k] * rhs.0[k][c]).sum();
            }
        }
        Self(out)
    }
    pub fn transform_point(self, p: [f32;3]) -> [f32;3] {
        std::array::from_fn(|r| self.0[r][0]*p[0]+self.0[r][1]*p[1]+self.0[r][2]*p[2]+self.0[r][3])
    }
    /// Inverse transpose of the linear part; singular transforms have no normal matrix.
    pub fn normal_matrix(self) -> Option<Matrix3f> {
        let [[a,b,c,_],[d,e,f,_],[g,h,i,_],_] = self.0;
        let det = a*(e*i-f*h)-b*(d*i-f*g)+c*(d*h-e*g);
        if !det.is_finite() || det == 0. { return None; }
        Some(Matrix3f([
            [(e*i-f*h)/det,(f*g-d*i)/det,(d*h-e*g)/det],
            [(c*h-b*i)/det,(a*i-c*g)/det,(b*g-a*h)/det],
            [(b*f-c*e)/det,(c*d-a*f)/det,(a*e-b*d)/det],
        ]))
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix3f(pub [[f32;3];3]);
impl Matrix3f {
    pub fn transform(self, v: [f32;3]) -> [f32;3] {
        std::array::from_fn(|r| self.0[r][0]*v[0]+self.0[r][1]*v[1]+self.0[r][2]*v[2])
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quaternionf { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Quaternionf {
    /// Normalize a finite nonzero quaternion and convert it to SDK axis/degrees.
    pub fn normalized_axis_angle(self) -> Option<(Self, [f32; 3], f32)> {
        let q = [self.x as f64, self.y as f64, self.z as f64, self.w as f64];
        let norm = q.iter().map(|v| v * v).sum::<f64>().sqrt();
        if !norm.is_finite() || norm == 0. { return None; }
        let [x,y,z,w] = q.map(|v| v / norm);
        let length = (x*x+y*y+z*z).sqrt();
        let axis = if length == 0. { [1.,0.,0.] } else { [(x/length) as f32,(y/length) as f32,(z/length) as f32] };
        let degrees = (2. * length.atan2(w)).to_degrees() as f32;
        Some((Self { x:x as f32,y:y as f32,z:z as f32,w:w as f32 }, axis, degrees))
    }
    pub fn matrix(self) -> Matrix4f {
        let Self{x,y,z,w}=self;
        Matrix4f([
            [1.-2.*(y*y+z*z),2.*(x*y-z*w),2.*(x*z+y*w),0.],
            [2.*(x*y+z*w),1.-2.*(x*x+z*z),2.*(y*z-x*w),0.],
            [2.*(x*z-y*w),2.*(y*z+x*w),1.-2.*(x*x+y*y),0.],
            [0.,0.,0.,1.],
        ])
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis { XP, YP, ZP, XN, YN, ZN }
impl Axis {
    pub fn rotation_degrees(self, degrees: f32) -> Quaternionf {
        let (s,w) = (degrees.to_radians()*0.5).sin_cos();
        let [x,y,z] = match self { Self::XP=>[s,0.,0.], Self::YP=>[0.,s,0.], Self::ZP=>[0.,0.,s], Self::XN=>[-s,0.,0.], Self::YN=>[0.,-s,0.], Self::ZN=>[0.,0.,-s] };
        Quaternionf{x,y,z,w}
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose { matrix: Matrix4f }
impl Pose {
    pub fn pose(&self) -> Matrix4f { self.matrix }
    pub fn normal(&self) -> Option<Matrix3f> { self.matrix.normal_matrix() }
}
#[derive(Clone, Debug)]
pub struct PoseStack { stack: Vec<Pose> }
impl Default for PoseStack {
    fn default() -> Self { Self { stack: vec![Pose { matrix: Matrix4f::identity() }] } }
}
impl PoseStack {
    pub fn new() -> Self { Self::default() }
    pub fn push_pose(&mut self) { self.stack.push(*self.last()); }
    /// Returns false without changing the stack at its root.
    pub fn pop_pose(&mut self) -> bool { if self.stack.len() == 1 { false } else { self.stack.pop(); true } }
    pub fn last(&self) -> &Pose { self.stack.last().expect("pose stack always has its root") }
    fn apply(&mut self, transform: Matrix4f) { let top = self.stack.last_mut().expect("pose stack always has its root"); top.matrix = top.matrix.multiply(transform); }
    pub fn translate(&mut self, x:f32, y:f32, z:f32) { let mut m=Matrix4f::identity(); m.0[0][3]=x; m.0[1][3]=y; m.0[2][3]=z; self.apply(m); }
    pub fn scale(&mut self, x:f32, y:f32, z:f32) { let mut m=Matrix4f::identity(); m.0[0][0]=x; m.0[1][1]=y; m.0[2][2]=z; self.apply(m); }
    /// Expects a unit quaternion; `Axis::rotation_degrees` produces one.
    pub fn mul_pose(&mut self, rotation: Quaternionf) { self.apply(rotation.matrix()); }
}
