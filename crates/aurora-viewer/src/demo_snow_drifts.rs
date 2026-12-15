//! AURORA_DEMO_SNOW_DRIFTS=1: where snow piles up (with `AURORA_SNOW` and
//! `AURORA_SNOW_LYING`, deep snow on to see it stand): a pitched roof at 35°
//! north of the arrival, its eaves 2.6 m up, and a wall 3 m west of its middle, in a
//! steady west wind. The snow slides off the roof and piles along the ground
//! under both its eaves; the wind drops a drift east of the wall, where the
//! slanted snow comes down past it (env.wgsl `snow_pile`). The roof stands
//! alone, with no walls under it: the ground under it stays bare.
//! `AURORA_DEMO_SNOW_DRIFTS=above`: the camera high over the wall and the
//! roof, looking down (with `AURORA_RAIN_DEBUG=snow`, the deeper the snow,
//! the brighter its green). `ridge`: from the south, looking up at the
//! ridge (`ridge-high`: from as high as it, along it) (with `AURORA_DEMO_POS`, my avatar nearer or farther: deep snow's
//! cells coarser with the distance).
//! South-west of the arrival, two parasols over low tables: a curved canopy
//! (a dome's thin shell) and a flat disc tilted 15°, each on a pole, where deep
//! snow must end at the canopy's rim and lie apart on the table under it
//! (`parasol`: the camera on them, with `AURORA_DEMO_POS=121,125`). North of
//! them, a house with a gable roof past its walls (`house`: the camera over
//! it, with `AURORA_DEMO_POS=123,129`).

use super::*;

const ROOF_SOUTH: u32 = 3_700_101;
const ROOF_NORTH: u32 = 3_700_102;
const WALL: u32 = 3_700_103;
const PARASOLS: u32 = 3_700_110;
const HOUSE: u32 = 3_700_120;

/// A house west of the arrival as roofs are built: stone walls, a gable
/// roof of thick slabs at 30° over them, past the walls at its eaves and
/// gables; its ridge along x.
const HOUSE_AT: (f32, f32) = (121.0, 132.5);
const HOUSE_SIZE: (f32, f32) = (5.0, 4.0);
const HOUSE_WALL: f32 = 2.6;
const HOUSE_PITCH: f32 = 0.52;

/// Where the two parasols stand (the dome's, the tilted disc's), and how
/// high their canopies are.
const PARASOL_AT: [(f32, f32); 2] = [(123.0, 127.5), (123.0, 123.0)];
const CANOPY_UP: f32 = 2.3;

/// The roof's pitch (radians, 35°: steep enough for the snow to slide off).
const PITCH: f32 = 0.61;
/// Each of its two planes' length down the slope (m).
const SLOPE: f32 = 2.4;
/// Where its ridge runs (along x), and how high above the floor.
const RIDGE: (f32, f32) = (133.0, 134.0);
const RIDGE_UP: f32 = 4.0;

pub fn enabled() -> bool {
    std::env::var_os("AURORA_DEMO_SNOW_DRIFTS").is_some()
}

fn slab(id: u32, at: Vec3, rot: Quat, size: Vec3, color: [f32; 4]) -> ObjectUpdate {
    let boxp = shape(LL_PCODE_PATH_LINE, LL_PCODE_PROFILE_SQUARE, 100, 0, 0);
    prim(id, at, rot, size, boxp, te(color, 0, false, 0.0), ExtraParams::default(), "")
}

/// One of the roof's planes: `side` -1 the south one, 1 the north one; its
/// width across the slope along y, turned about x so that it rises to the
/// ridge.
fn roof_plane(side: f32) -> (Vec3, Quat) {
    let (x, y) = RIDGE;
    let ridge = Vec3::new(x, y, floor_at(x, y) + RIDGE_UP);
    let down = Vec3::new(0.0, side * PITCH.cos(), -PITCH.sin()) * SLOPE * 0.5;
    (ridge + down, Quat::from_rotation_x(-side * PITCH))
}

/// The camera on them at frame 61, from the south-east and above (`above`:
/// high over them, looking down).
pub fn view(frame: u64) -> Option<(Vec3, Vec3)> {
    if !enabled() || frame != 61 {
        return None;
    }
    if std::env::var("AURORA_DEMO_SNOW_DRIFTS").is_ok_and(|v| v.trim() == "above") {
        let at = Vec3::new(131.0, 134.0, floor_at(131.0, 134.0));
        return Some((at + Vec3::new(0.0, -1.0, 11.0), at));
    }
    if std::env::var("AURORA_DEMO_SNOW_DRIFTS").is_ok_and(|v| v.trim() == "parasol") {
        // from the east, a little over the canopies, on both
        let at = Vec3::new(123.0, 125.25, floor_at(123.0, 125.25) + 1.2);
        return Some((at + Vec3::new(5.5, -1.5, 2.2), at));
    }
    if std::env::var("AURORA_DEMO_SNOW_DRIFTS").is_ok_and(|v| v.trim() == "house") {
        // from the south-east and well above, on its roof
        let (x, y) = HOUSE_AT;
        let at = Vec3::new(x, y, floor_at(x, y) + HOUSE_WALL + 0.5);
        return Some((at + Vec3::new(4.5, -5.0, 4.5), at));
    }
    if std::env::var("AURORA_DEMO_SNOW_DRIFTS").is_ok_and(|v| v.trim() == "ridge") {
        // from the south, a little under the ridge, looking up the south
        // plane at it (with AURORA_DEMO_POS, my avatar nearer or farther:
        // deep snow's cells there finer or coarser)
        let (x, y) = RIDGE;
        let at = Vec3::new(x, y, floor_at(x, y) + RIDGE_UP);
        return Some((at + Vec3::new(-1.5, -4.5, -0.6), at));
    }
    if std::env::var("AURORA_DEMO_SNOW_DRIFTS").is_ok_and(|v| v.trim() == "ridge-high") {
        // the same, from as high as the ridge, along it
        let (x, y) = RIDGE;
        let at = Vec3::new(x, y, floor_at(x, y) + RIDGE_UP);
        return Some((at + Vec3::new(-5.0, -2.0, 0.3), at + Vec3::new(1.0, 0.0, 0.0)));
    }
    let at = Vec3::new(131.0, 133.5, floor_at(131.0, 133.5) + 0.5);
    Some((at + Vec3::new(5.0, -7.0, 2.5), at))
}

pub fn tick(world: &mut crate::world::World, frame: u64) {
    if !enabled() || frame != 60 {
        return;
    }
    let roof = [0.45, 0.3, 0.25, 1.0];
    let (south, south_rot) = roof_plane(-1.0);
    let (north, north_rot) = roof_plane(1.0);
    let size = Vec3::new(4.0, SLOPE, 0.1);
    let wall_at = Vec3::new(128.5, 134.0, floor_at(128.5, 134.0) + 0.75);
    let mut objects = vec![
        slab(ROOF_SOUTH, south, south_rot, size, roof),
        slab(ROOF_NORTH, north, north_rot, size, roof),
        slab(WALL, wall_at, Quat::IDENTITY, Vec3::new(0.3, 3.0, 1.5), [0.6, 0.6, 0.62, 1.0]),
    ];
    objects.extend(parasols());
    objects.extend(house());
    log::info!("demo snow drifts: a pitched roof and a wall in a west wind");
    world.apply(NetEvent::ObjectUpdates { handle: HANDLE, objects });
}

/// The two parasols, each a pole, a canopy and a low table under it: a
/// dome's thin shell (its upper half, 95 % hollow) and a flat disc tilted 15°.
fn parasols() -> Vec<ObjectUpdate> {
    let cloth = [0.25, 0.3, 0.28, 1.0];
    let wood = [0.4, 0.28, 0.18, 1.0];
    let pole = shape(LL_PCODE_PATH_LINE, LL_PCODE_PROFILE_CIRCLE, 100, 0, 0);
    let disc = shape(LL_PCODE_PATH_LINE, LL_PCODE_PROFILE_CIRCLE, 100, 0, 0);
    let dome = RawShape {
        path_curve: LL_PCODE_PATH_CIRCLE,
        profile_curve: LL_PCODE_PROFILE_CIRCLE_HALF,
        path_scale_x: 100,
        path_scale_y: 100,
        profile_end: 25_000,
        profile_hollow: 47_500,
        ..Default::default()
    }
    .to_params();
    let mut out = Vec::new();
    for (k, &(x, y)) in PARASOL_AT.iter().enumerate() {
        let id = PARASOLS + 4 * k as u32;
        let f = floor_at(x, y);
        let flat = te(cloth, 0, false, 0.0);
        let rod = Vec3::new(0.06, 0.06, CANOPY_UP);
        out.push(prim(id, Vec3::new(x, y, f + CANOPY_UP * 0.5), Quat::IDENTITY, rod, pole, te(wood, 0, false, 0.0), ExtraParams::default(), ""));
        let canopy = if k == 0 {
            prim(id + 1, Vec3::new(x, y, f + CANOPY_UP), Quat::IDENTITY, Vec3::new(2.8, 2.8, 1.0), dome, flat, ExtraParams::default(), "")
        } else {
            prim(id + 1, Vec3::new(x, y, f + CANOPY_UP), Quat::from_rotation_x(0.26), Vec3::new(2.6, 2.6, 0.04), disc, flat, ExtraParams::default(), "")
        };
        out.push(canopy);
        out.push(slab(id + 2, Vec3::new(x + 0.3, y, f + 0.375), Quat::IDENTITY, Vec3::new(1.6, 0.8, 0.75), wood));
    }
    out
}

/// The house: four walls, a gable's triangle over each end wall (a square
/// turned 45° about x, its lower half in the house) and the roof's two slabs.
fn house() -> Vec<ObjectUpdate> {
    let stone = [0.42, 0.4, 0.37, 1.0];
    let roof = [0.3, 0.2, 0.17, 1.0];
    let (cx, cy) = HOUSE_AT;
    let (w, d) = HOUSE_SIZE;
    let f = floor_at(cx, cy);
    let t = 0.25;
    let up = f + HOUSE_WALL * 0.5;
    let mut out = vec![
        slab(HOUSE, Vec3::new(cx, cy - d * 0.5, up), Quat::IDENTITY, Vec3::new(w, t, HOUSE_WALL), stone),
        slab(HOUSE + 1, Vec3::new(cx, cy + d * 0.5, up), Quat::IDENTITY, Vec3::new(w, t, HOUSE_WALL), stone),
        slab(HOUSE + 2, Vec3::new(cx - w * 0.5, cy, up), Quat::IDENTITY, Vec3::new(t, d, HOUSE_WALL), stone),
        slab(HOUSE + 3, Vec3::new(cx + w * 0.5, cy, up), Quat::IDENTITY, Vec3::new(t, d, HOUSE_WALL), stone),
    ];
    // the gables: a square's upper half, its peak just under the ridge (at
    // 45°, steeper than the roof: narrower than the end wall)
    let rise = d * 0.5 * HOUSE_PITCH.tan();
    let side = rise * std::f32::consts::SQRT_2 * 0.95;
    let tilt = Quat::from_rotation_x(std::f32::consts::FRAC_PI_4);
    for (k, x) in [cx - w * 0.5, cx + w * 0.5].into_iter().enumerate() {
        out.push(slab(HOUSE + 4 + k as u32, Vec3::new(x, cy, f + HOUSE_WALL), tilt, Vec3::new(t, side, side), stone));
    }
    // the roof: 0.5 m past the eaves, 0.3 m past the gables, 20 cm thick
    let (over, end, thick) = (0.5, 0.3, 0.2);
    let slope = (d * 0.5 + over) / HOUSE_PITCH.cos();
    let ridge = Vec3::new(cx, cy, f + HOUSE_WALL + rise + thick * 0.5);
    for (k, s) in [-1.0f32, 1.0].into_iter().enumerate() {
        let down = Vec3::new(0.0, s * HOUSE_PITCH.cos(), -HOUSE_PITCH.sin()) * slope * 0.5;
        out.push(slab(HOUSE + 6 + k as u32, ridge + down, Quat::from_rotation_x(-s * HOUSE_PITCH), Vec3::new(w + 2.0 * end, slope, thick), roof));
    }
    out
}

/// A steady west wind in the weather drawn (never the settings, which the
/// demo shares with the viewer's own file).
pub fn weather(now: &mut crate::weather::WeatherSettings) {
    if !enabled() {
        return;
    }
    now.wind_on = true;
    now.wind_min = 0.65;
    now.wind_max = 0.75;
    now.wind_follow_region = false;
    now.wind_from = 270.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_roof_planes_meet_at_the_ridge_and_slope_down_to_their_eaves() {
        for side in [-1.0f32, 1.0] {
            let (centre, rot) = roof_plane(side);
            // the plane's far ends along its slope (its local y)
            let along = rot * Vec3::Y * SLOPE * 0.5;
            let (a, b) = (centre + along, centre - along);
            let (top, eave) = if a.z > b.z { (a, b) } else { (b, a) };
            assert!((top.y - RIDGE.1).abs() < 1e-3, "{side}: {top:?}");
            // the eave on its own side, 1.38 m below the ridge
            assert!((eave.y - RIDGE.1).signum() == side && (top.z - eave.z - SLOPE * PITCH.sin()).abs() < 1e-3);
        }
    }
}
