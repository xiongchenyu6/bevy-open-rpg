//! Walkable ground of a location: heights, distance to the nearest edge, movement and paths.

use std::{cmp::Reverse, collections::BinaryHeap};

use bevy::prelude::*;

/// Longest move tested in one go; well under the thinnest wall.
const STEP: f32 = 0.08;

#[derive(Debug, Clone)]
pub struct Ground {
    width: usize,
    depth: usize,
    cell: f32,
    origin: Vec2,
    /// Metres above the picture's zero level.
    height: Vec<f32>,
    /// Metres to the nearest wall, ledge or water.
    clear: Vec<f32>,
}

impl Ground {
    /// `raw` is height in centimetres above -8 m (u16) for every cell, then clearance in 2 cm units (u8).
    pub fn new(
        [width, depth]: [usize; 2],
        cell: f32,
        origin: Vec2,
        raw: &[u8],
    ) -> Result<Self, String> {
        let n = width * depth;
        if raw.len() != n * 3 {
            return Err(format!(
                "grid {width}x{depth} needs {} bytes, got {}",
                n * 3,
                raw.len()
            ));
        }
        let (height, clear) = raw.split_at(n * 2);
        Ok(Self {
            width,
            depth,
            cell,
            origin,
            height: height
                .as_chunks()
                .0
                .iter()
                .map(|b| u16::from_le_bytes(*b) as f32 * 0.01 - 8.0)
                .collect(),
            clear: clear.iter().map(|b| *b as f32 * 0.02).collect(),
        })
    }

    fn corner(&self, p: Vec2) -> Option<(usize, usize, Vec2)> {
        let q = (p - self.origin) / self.cell - 0.5;
        (q.x >= 0.0 && q.y >= 0.0 && q.x < (self.width - 1) as f32 && q.y < (self.depth - 1) as f32)
            .then(|| (q.x as usize, q.y as usize, q.fract()))
    }

    /// Metres to the nearest edge; 0 where nobody can stand.
    pub fn clearance(&self, p: Vec2) -> f32 {
        let Some((x, y, f)) = self.corner(p) else {
            return 0.0;
        };
        let at = |dx, dy| self.clear[(y + dy) * self.width + x + dx];
        at(0, 0)
            .lerp(at(1, 0), f.x)
            .lerp(at(0, 1).lerp(at(1, 1), f.x), f.y)
    }

    /// Height to stand at. Cells nobody can stand on are left out, so edges do not dip.
    pub fn height(&self, p: Vec2) -> f32 {
        let Some((x, y, f)) = self.corner(p) else {
            return 0.0;
        };
        let (mut sum, mut weight) = (0.0, 0.0);
        for (dx, dy, w) in [
            (0, 0, (1.0 - f.x) * (1.0 - f.y)),
            (1, 0, f.x * (1.0 - f.y)),
            (0, 1, (1.0 - f.x) * f.y),
            (1, 1, f.x * f.y),
        ] {
            let i = (y + dy) * self.width + x + dx;
            let w = w * if self.clear[i] > 0.0 { 1.0 } else { 1e-3 } + 1e-6;
            sum += self.height[i] * w;
            weight += w;
        }
        sum / weight
    }

    fn away_from_edge(&self, p: Vec2) -> Vec2 {
        let h = self.cell;
        Vec2::new(
            self.clearance(p + Vec2::X * h) - self.clearance(p - Vec2::X * h),
            self.clearance(p + Vec2::Y * h) - self.clearance(p - Vec2::Y * h),
        )
        .normalize_or_zero()
    }

    /// Moves a body of `radius` from `from` by `delta`, sliding along anything in the way.
    pub fn slide(&self, from: Vec2, delta: Vec2, radius: f32) -> Vec2 {
        let steps = (delta.length() / STEP).ceil().max(1.0);
        let mut p = from;
        for _ in 0..steps as usize {
            let mut q = p + delta / steps;
            for _ in 0..4 {
                let short = radius - self.clearance(q);
                if short <= 0.0 {
                    break;
                }
                q += self.away_from_edge(q) * short.min(STEP);
            }
            // squeezed into a corner: stay on the last good spot
            if self.clearance(q) < (radius - 0.02).min(self.clearance(p)) {
                break;
            }
            p = q;
        }
        p
    }

    /// From now on nobody gets nearer to `spot` than `radius`: a fire, or somebody who stands there.
    pub fn keep_off(&mut self, spot: Vec2, radius: f32) {
        // the widest clearance a file can hold
        let far = radius + 255.0 * 0.02;
        let corner = |p: Vec2| ((p - self.origin) / self.cell).max(Vec2::ZERO).as_uvec2();
        let (low, high) = (corner(spot - far), corner(spot + far));
        for y in low.y as usize..(high.y as usize + 1).min(self.depth) {
            for x in low.x as usize..(high.x as usize + 1).min(self.width) {
                let i = y * self.width + x;
                let room = (self.centre_of(i).distance(spot) - radius).max(0.0);
                self.clear[i] = self.clear[i].min(room);
            }
        }
    }

    pub fn fits(&self, p: Vec2, radius: f32) -> bool {
        self.clearance(p) >= radius
    }

    /// Whether a body can walk straight from `a` to `b`.
    pub fn clear_line(&self, a: Vec2, b: Vec2, radius: f32) -> bool {
        let n = (a.distance(b) / STEP).ceil().max(1.0);
        (0..=n as usize).all(|i| self.fits(a.lerp(b, i as f32 / n), radius))
    }

    fn cell_of(&self, p: Vec2) -> Option<usize> {
        let q = (p - self.origin) / self.cell;
        (q.x >= 0.0 && q.y >= 0.0 && q.x < self.width as f32 && q.y < self.depth as f32)
            .then(|| q.y as usize * self.width + q.x as usize)
    }

    fn centre_of(&self, i: usize) -> Vec2 {
        self.origin
            + (Vec2::new((i % self.width) as f32, (i / self.width) as f32) + 0.5) * self.cell
    }

    /// Closest spot to `p` where a body of `radius` fits, within 6 m.
    pub fn nearest_open(&self, p: Vec2, radius: f32) -> Option<Vec2> {
        if self.fits(p, radius) {
            return Some(p);
        }
        let reach = (6.0 / self.cell) as i32;
        let q = ((p - self.origin) / self.cell).as_ivec2();
        let mut best = None;
        for y in (q.y - reach).max(0)..(q.y + reach).min(self.depth as i32) {
            for x in (q.x - reach).max(0)..(q.x + reach).min(self.width as i32) {
                let c = self.centre_of(y as usize * self.width + x as usize);
                let d = c.distance_squared(p);
                if best.is_none_or(|(b, _)| d < b) && self.fits(c, radius) {
                    best = Some((d, c));
                }
            }
        }
        best.map(|(_, c)| c)
    }

    /// Shortest comfortable path for a body of `radius`, as the corners to walk to. The start is left out.
    pub fn path(&self, from: Vec2, to: Vec2, radius: f32) -> Option<Vec<Vec2>> {
        let (from, to) = (
            self.nearest_open(from, radius)?,
            self.nearest_open(to, radius)?,
        );
        if self.clear_line(from, to, radius) {
            return Some(vec![to]);
        }
        let (start, goal) = (self.cell_of(from)?, self.cell_of(to)?);
        let mut cost = vec![u32::MAX; self.clear.len()];
        let mut came = vec![u32::MAX; self.clear.len()];
        let mut open = BinaryHeap::new();
        let guess = |i: usize| {
            let (dx, dy) = (
                (i % self.width).abs_diff(goal % self.width),
                (i / self.width).abs_diff(goal / self.width),
            );
            (10 * dx.max(dy) + 4 * dx.min(dy)) as u32
        };
        cost[start] = 0;
        open.push(Reverse((guess(start), start)));
        while let Some(Reverse((f, i))) = open.pop() {
            if i == goal {
                break;
            }
            if f > cost[i] + guess(i) {
                continue;
            }
            let (x, y) = ((i % self.width) as i32, (i / self.width) as i32);
            for (dx, dy, step) in [
                (1, 0, 10),
                (-1, 0, 10),
                (0, 1, 10),
                (0, -1, 10),
                (1, 1, 14),
                (1, -1, 14),
                (-1, 1, 14),
                (-1, -1, 14),
            ] {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= self.width as i32 || ny >= self.depth as i32 {
                    continue;
                }
                let n = ny as usize * self.width + nx as usize;
                if self.clear[n] < radius && n != goal {
                    continue;
                }
                let tight = ((0.8 - self.clear[n]).max(0.0) * 10.0) as u32; // keep a natural distance from walls
                let c = cost[i] + step + tight;
                if c < cost[n] {
                    cost[n] = c;
                    came[n] = i as u32;
                    open.push(Reverse((c + guess(n), n)));
                }
            }
        }
        if cost[goal] == u32::MAX {
            return None;
        }
        let mut cells = vec![to];
        let mut i = goal;
        while i != start {
            i = came[i] as usize;
            cells.push(self.centre_of(i));
        }
        cells.reverse();
        cells[0] = from;
        // pull the string tight
        let (mut path, mut at) = (Vec::new(), 0);
        while at + 1 < cells.len() {
            let mut next = at + 1;
            let mut stride = 32;
            while stride > 0 {
                if next + stride < cells.len()
                    && self.clear_line(cells[at], cells[next + stride], radius)
                {
                    next += stride;
                } else {
                    stride /= 2;
                }
            }
            path.push(cells[next]);
            at = next;
        }
        Some(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_way_leads_around_whoever_stands_in_it() {
        let mut ground = walled();
        let (from, to, there) = (
            Vec2::new(2.0, 2.0),
            Vec2::new(8.0, 2.0),
            Vec2::new(5.0, 2.0),
        );
        assert_eq!(ground.path(from, to, 0.3), Some(vec![to]));
        ground.keep_off(there, 0.3);
        let mut at = from;
        for corner in ground.path(from, to, 0.3).expect("a way around") {
            let steps = (0..=20).map(|i| at.lerp(corner, i as f32 / 20.0));
            assert!(steps.into_iter().all(|p| p.distance(there) > 0.5));
            at = corner;
        }
        assert!(at.distance(to) < 0.01);
        let pushed = ground.slide(from, to - from, 0.3);
        assert!(pushed.distance(there) > 0.5, "went through: {pushed}");
    }

    /// 12 x 12 m of open floor with a wall across the middle that has one gap.
    fn walled() -> Ground {
        let (n, cell) = (96, 0.125);
        let wall = |x: usize, y: usize| (46..50).contains(&y) && !(60..76).contains(&x);
        let mut raw = [0x20, 0x03].repeat(n * n);
        for y in 0..n {
            for x in 0..n {
                let mut d: f32 = f32::MAX;
                if wall(x, y) {
                    d = 0.0;
                } else {
                    d = d.min((x.min(n - 1 - x).min(y).min(n - 1 - y)) as f32 * cell);
                    for wy in 46..50usize {
                        for wx in 0..n {
                            if wall(wx, wy) {
                                d = d.min(
                                    ((wx.abs_diff(x).pow(2) + wy.abs_diff(y).pow(2)) as f32).sqrt()
                                        * cell,
                                );
                            }
                        }
                    }
                }
                raw.push((d / 0.02).min(255.0) as u8);
            }
        }
        Ground::new([n, n], cell, Vec2::ZERO, &raw).unwrap()
    }

    #[test]
    fn a_body_never_enters_a_wall() {
        let g = walled();
        let mut p = Vec2::new(3.0, 3.0);
        for _ in 0..200 {
            p = g.slide(p, Vec2::new(0.0, 0.2), 0.3);
            assert!(g.clearance(p) >= 0.27, "{p} has {}", g.clearance(p));
        }
        assert!(p.y < 5.75, "walked through the wall to {p}");
    }

    #[test]
    fn a_body_slides_along_a_wall() {
        let g = walled();
        let mut p = Vec2::new(2.0, 5.2);
        for _ in 0..60 {
            p = g.slide(p, Vec2::new(0.06, 0.06), 0.3);
        }
        assert!(p.x > 4.5, "stuck at {p}");
    }

    #[test]
    fn a_long_move_cannot_jump_the_wall() {
        let g = walled();
        assert!(g.slide(Vec2::new(3.0, 3.0), Vec2::new(0.0, 6.0), 0.3).y < 5.75);
    }

    #[test]
    fn the_path_uses_the_gap() {
        let g = walled();
        let path = g
            .path(Vec2::new(2.0, 2.0), Vec2::new(2.0, 10.0), 0.3)
            .unwrap();
        let mut at = Vec2::new(2.0, 2.0);
        for p in &path {
            assert!(g.clear_line(at, *p, 0.28), "{at} -> {p}");
            at = *p;
        }
        assert!(at.distance(Vec2::new(2.0, 10.0)) < 0.2);
        assert!(path.iter().any(|p| (7.4..9.6).contains(&p.x)), "{path:?}");
    }

    #[test]
    fn a_blocked_spot_moves_to_the_nearest_open_one() {
        let g = walled();
        let p = g.nearest_open(Vec2::new(3.0, 6.0), 0.3).unwrap();
        assert!(g.fits(p, 0.3) && p.distance(Vec2::new(3.0, 6.0)) < 0.8);
    }
}
