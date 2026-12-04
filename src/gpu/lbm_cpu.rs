// Setting up default values for velocity, weight and order
const CX: [isize; 9] = [0, 1, 0, -1, 0, 1, -1, -1, 1];
const CY: [isize; 9] = [0, 0, 1, 0, -1, 1, 1, -1, -1];

const W: [f64; 9] = [
    4.0 / 9.0,
    1.0 / 9.0,
    1.0 / 9.0,
    1.0 / 9.0,
    1.0 / 9.0,
    1.0 / 36.0,
    1.0 / 36.0,
    1.0 / 36.0,
    1.0 / 36.0,
];

const OPP: [usize; 9] = [0, 3, 4, 1, 2, 7, 8, 5, 6];

pub struct Cell {
    distribution: [f32; 9],
}

pub struct Lattice {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
}

impl Cell {
    fn new(distribution: [f32; 9]) -> Self {
        Self { distribution }
    }

    fn equilibrium(rho: f32, [ux, uy]: [f32; 2]) -> [f32; 9] {
        let speed_squared = ux * ux + uy * uy;

        std::array::from_fn(|i| {
            let cu = CX[i] as f32 * ux + CY[i] as f32 * uy;
            W[i] as f32 * rho * (1.0 + 3.0 * cu + 4.5 * cu * cu - 1.5 * speed_squared)
        })
   }
}

impl Lattice {
    pub fn new(
        [w, h]: [usize; 2],
        vel: [f32; 2],
        rho: f32,
    ) -> Self {
        let distribution = Cell::equilibrium(rho, vel); 
        let cells = (0..w*h)
            .map(|_| Cell::new( distribution ))
            .collect();

        Self {
            width: w,
            height: h,
            cells: cells, 
        }
    }
}
