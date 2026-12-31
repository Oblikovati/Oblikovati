// SPDX-License-Identifier: GPL-2.0-only
//! The path of the ball of a surface fillet: stations at the places of the radius law, and a new
//! station at each place between them (#4252, #4405).

use super::fillet_ball::solve_ball_station;
use super::fillet_size::FilletSize;
use super::fillet_solver::{FilletStation, make_ball_problem, select_spine_direction};
use super::radius_law::{FilletRadiusLaw, eval_pchip_stations};
use super::station_places::{self, StationPlace};
use super::surface_fillet::{FilletPath, SurfaceFilletSpec};

/// The number of traces for a radius law. The length comes from the edge, which changes little with
/// the radius, thus three traces are usually sufficient.
const LENGTH_PASSES: usize = 16;

pub(super) struct FilletSpine {
    sweep: StationSweep,
    /// The ball moves along surface B, and the two surfaces of `sweep` are exchanged.
    is_swapped: bool,
    places: Vec<StationPlace>,
    stations: Vec<FilletStation>,
}

impl FilletSpine {
    /// Trace along surface A, or along surface B when it is shorter along the intersection.
    ///
    /// Example: `let spine = FilletSpine::trace(&spec, (1.0, 1.0), 0.8, 9)?;`
    pub(super) fn trace(
        spec: &SurfaceFilletSpec,
        signs: (f64, f64),
        initial_r: f64,
        count: usize,
    ) -> Result<Self, String> {
        Self::along_first(spec.clone(), signs, initial_r, count).or_else(|cause| {
            let other = with_sides_exchanged(spec);
            let spine = Self::along_first(other, (signs.1, signs.0), initial_r, count);
            let exchanged = |spine: Self| Self {
                is_swapped: true,
                stations: spine.stations.into_iter().map(swap_station).collect(),
                ..spine
            };
            spine.map(exchanged).map_err(|_| cause)
        })
    }

    fn along_first(
        spec: SurfaceFilletSpec,
        signs: (f64, f64),
        initial_r: f64,
        count: usize,
    ) -> Result<Self, String> {
        let (a, b) = (&spec.surface_a, &spec.surface_b);
        let (sweep_u_a, seed) = select_spine_direction(a, b, signs.0, signs.1, initial_r)?;
        let sweep = StationSweep::new(spec, sweep_u_a, signs);
        let (places, stations) = sweep.trace_all(count, seed, initial_r)?;
        Ok(Self {
            sweep,
            is_swapped: false,
            places,
            stations,
        })
    }

    /// The stations in the order of the spine, with surface A first.
    pub(super) fn stations(&self) -> &[FilletStation] {
        &self.stations
    }

    /// The traced stations with their parameters.
    pub(super) fn into_path(self) -> FilletPath {
        FilletPath {
            places: self.parameters(),
            stations: self.stations,
        }
    }

    /// The parameter of each station.
    pub(super) fn parameters(&self) -> Vec<f64> {
        self.places.iter().map(|place| place.t).collect()
    }

    /// The station at the parameter `t`. The nearest known station is the start of the solution.
    pub(super) fn station_at(&self, t: f64) -> Result<FilletStation, String> {
        if let Some(known) = self.places.iter().position(|place| place.t == t) {
            return Ok(self.stations[known]);
        }
        let near = self.exchanged_when_swapped(self.nearest_station(t)?);
        let across = if self.sweep.sweep_u_a {
            near.va
        } else {
            near.ua
        };
        let position = self.position_at(t);
        let start = [across, near.ub, near.vb];
        let place = StationPlace { t, position };
        let (_, station) = self.sweep.solve(place, near.radius, start)?;
        Ok(self.exchanged_when_swapped(station))
    }

    fn nearest_station(&self, t: f64) -> Result<FilletStation, String> {
        let distance = |index: &usize| (self.places[*index].t - t).abs();
        let nearest = (0..self.places.len()).min_by(|a, b| distance(a).total_cmp(&distance(b)));
        nearest
            .map(|index| self.stations[index])
            .ok_or_else(|| "a fillet needs a section".to_string())
    }

    /// Change between the order of the caller and the order of `sweep`.
    fn exchanged_when_swapped(&self, station: FilletStation) -> FilletStation {
        if self.is_swapped {
            swap_station(station)
        } else {
            station
        }
    }

    /// The part of the length before `t`, as a smooth function through the known positions.
    fn position_at(&self, t: f64) -> f64 {
        let known = self.places.iter().map(|place| (place.t, place.position));
        eval_pchip_stations(&known.collect::<Vec<_>>(), t)
    }
}

fn with_sides_exchanged(spec: &SurfaceFilletSpec) -> SurfaceFilletSpec {
    let mut other = spec.clone();
    std::mem::swap(&mut other.surface_a, &mut other.surface_b);
    std::mem::swap(&mut other.flip_normal_a, &mut other.flip_normal_b);
    other
}

fn swap_station(st: FilletStation) -> FilletStation {
    FilletStation {
        ua: st.ub,
        va: st.vb,
        ub: st.ua,
        vb: st.va,
        radius: st.radius,
        center: st.center,
        pa: st.pb,
        pb: st.pa,
    }
}

type Trace = (Vec<StationPlace>, Vec<FilletStation>);

struct StationSweep {
    spec: SurfaceFilletSpec,
    sweep_u_a: bool,
    signs: (f64, f64),
}

impl StationSweep {
    fn new(spec: SurfaceFilletSpec, sweep_u_a: bool, signs: (f64, f64)) -> Self {
        Self {
            spec,
            sweep_u_a,
            signs,
        }
    }

    fn trace_all(&self, count: usize, seed: [f64; 3], initial_r: f64) -> Result<Trace, String> {
        if let Some(law) = &self.spec.radius_law {
            return self.trace_law(law, count, seed, initial_r);
        }
        let places = station_places::uniform(count);
        let stations = self.trace(&places, seed, initial_r)?;
        Ok((places, stations))
    }

    /// The positions of a law are parts of the length, which only a trace gives.
    fn trace_law(
        &self,
        law: &FilletRadiusLaw,
        count: usize,
        seed: [f64; 3],
        initial_r: f64,
    ) -> Result<Trace, String> {
        let mut places = station_places::uniform(count);
        for _ in 0..LENGTH_PASSES {
            let stations = self.trace(&places, seed, initial_r)?;
            let next = station_places::along_length(law, count, &places, &stations);
            if station_places::is_settled(&places, &next) {
                return Ok((places, stations));
            }
            places = next;
        }
        Err("surface fillet: the positions of the radius stations do not settle".into())
    }

    /// Start near the middle, where the seed is, and continue to the two ends.
    fn trace(
        &self,
        places: &[StationPlace],
        seed: [f64; 3],
        initial_r: f64,
    ) -> Result<Vec<FilletStation>, String> {
        let from_middle = |i: &usize| (places[*i].t - 0.5).abs();
        let middle = (0..places.len()).min_by(|a, b| from_middle(a).total_cmp(&from_middle(b)));
        let middle = middle.ok_or("a fillet needs a section")?;
        let (x, at_middle) = self.solve(places[middle], initial_r, seed)?;
        let start = (x, at_middle.radius);
        let mut before = self.follow(places[..middle].iter().rev(), start)?;
        before.reverse();
        before.push(at_middle);
        before.extend(self.follow(places[middle + 1..].iter(), start)?);
        Ok(before)
    }

    fn follow<'p>(
        &self,
        places: impl Iterator<Item = &'p StationPlace>,
        (mut x, mut radius): ([f64; 3], f64),
    ) -> Result<Vec<FilletStation>, String> {
        let mut found = Vec::new();
        for place in places {
            let (next, station) = self.solve(*place, radius, x)?;
            (x, radius) = (next, station.radius);
            found.push(station);
        }
        Ok(found)
    }

    fn solve(
        &self,
        place: StationPlace,
        radius: f64,
        x: [f64; 3],
    ) -> Result<([f64; 3], FilletStation), String> {
        let spec = &self.spec;
        let target = spec.effective_radius_at(place.position);
        let surfs = (&spec.surface_a, &spec.surface_b);
        let make = |radius| make_ball_problem(surfs, self.signs, self.sweep_u_a, place.t, radius);
        match spec.kept_size() {
            FilletSize::Radius => solve_ball_station(&make(target), x),
            _ => spec.solve_sized_station(make, target, radius, x),
        }
    }
}
