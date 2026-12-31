use crate::blackhole::BlackHole;
use crate::geodesic::GeodesicState;

pub fn derivative(s: GeodesicState, bh: BlackHole) -> GeodesicState {
    let r = s.r;
    let rs = bh.rs;
    let gap = r - rs;

    let ddr = -rs * gap * s.dt.powi(2) / (2.0 * r.powi(3))
        + rs * s.dr.powi(2) / (2.0 * r * gap)
        + gap * s.dphi.powi(2);
    let ddt = -rs * s.dr * s.dt / (r * gap);
    let ddphi = -2.0 * s.dr * s.dphi / r;

    GeodesicState {
        t: s.dt,
        r: s.dr,
        phi: s.dphi,
        dt: ddt,
        dr: ddr,
        dphi: ddphi,
    }
}

