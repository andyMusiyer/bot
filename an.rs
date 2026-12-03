// CodinGame ODC 2026 Qualifications Bot (Rust 2021, zero dependencies)
// Verify against official rules: ALLOW_SAME_TURN_PROPAGATION & REQUIRE_CONTROL_FOR_PROPAGATION
use std::cmp::Ordering;
use std::collections::{HashSet, VecDeque};
use std::io::{self, BufRead, BufWriter, Write};
use std::time::{Duration, Instant};
const MAX_N: usize = 128;
const ALLOW_SAME_TURN_PROPAGATION: bool = false;
const REQUIRE_CONTROL_FOR_PROPAGATION: bool = true;
const TURN0_BUDGET_MS: u64 = 180;
const TURN_SOFT_BUDGET_MS: u64 = 24;
const TURN_HARD_BUDGET_MS: u64 = 30;
#[inline]
fn cmp_f32_desc(a: f32, b: f32) -> Ordering {
b.partial_cmp(&a).unwrap_or(Ordering::Equal)
}
#[inline]
fn can_propagate_units(my_u: i16, opp_u: i16) -> bool {
my_u >= 5 && (!REQUIRE_CONTROL_FOR_PROPAGATION || my_u > opp_u)
}
struct Graph {
n: usize,
adj: Vec<Vec<usize>>,
adj_mask: [u128; MAX_N],
deg: [u8; MAX_N],
two_hop: [u8; MAX_N],
dist: Vec<[u8; MAX_N]>,
ap_eligible: [bool; MAX_N],
centrality: [f32; MAX_N],
base_node_val: [f32; MAX_N],
comp_id: [u8; MAX_N],
single_comp: bool,
my_start: usize,
opp_start: usize,
midline_weight: [f32; MAX_N],
initialized_starts: bool,
}
impl Graph {
fn new(n: usize, edges: &[(usize, usize)]) -> Self {
let mut adj = vec![Vec::new(); n];
let mut adj_mask = [0u128; MAX_N];
for &(a, b) in edges {
if a < n && b < n && a != b && (adj_mask[a] & (1u128 << b)) == 0 {
adj[a].push(b);
adj[b].push(a);
adj_mask[a] |= 1u128 << b;
adj_mask[b] |= 1u128 << a;
}
}
let mut deg = [0u8; MAX_N];
let mut two_hop = [0u8; MAX_N];
for u in 0..n {
deg[u] = adj[u].len() as u8;
let mut mask = adj_mask[u];
for &v in &adj[u] {
mask |= adj_mask[v];
}
mask &= !(1u128 << u);
two_hop[u] = mask.count_ones() as u8;
}
let mut dist = vec![[255u8; MAX_N]; n];
let mut queue = VecDeque::with_capacity(n);
for (src, dist_src) in dist.iter_mut().enumerate().take(n) {
dist_src[src] = 0;
queue.clear();
queue.push_back(src);
while let Some(u) = queue.pop_front() {
let du = dist_src[u];
for &v in &adj[u] {
if dist_src[v] == 255 {
dist_src[v] = du + 1;
queue.push_back(v);
}
}
}
}
let mut comp_id = [255u8; MAX_N];
let mut comp_counts = Vec::new();
let mut cid = 0u8;
for u in 0..n {
if comp_id[u] == 255 {
let mut cnt = 0u8;
queue.clear();
queue.push_back(u);
comp_id[u] = cid;
while let Some(curr) = queue.pop_front() {
cnt += 1;
for &v in &adj[curr] {
if comp_id[v] == 255 {
comp_id[v] = cid;
queue.push_back(v);
}
}
}
comp_counts.push(cnt);
cid += 1;
}
}
let mut comp_size = [0u8; MAX_N];
for u in 0..n {
comp_size[u] = comp_counts[comp_id[u] as usize];
}
let mut is_articulation = [false; MAX_N];
let mut disc = vec![0usize; n];
let mut low = vec![0usize; n];
let mut visited = vec![false; n];
let mut timer = 0usize;
#[allow(clippy::too_many_arguments)]
fn dfs_ap(
u: usize,
parent: Option<usize>,
adj: &[Vec<usize>],
visited: &mut [bool],
disc: &mut [usize],
low: &mut [usize],
timer: &mut usize,
is_ap: &mut [bool; MAX_N],
) {
visited[u] = true;
*timer += 1;
disc[u] = *timer;
low[u] = *timer;
let mut children = 0usize;
for &v in &adj[u] {
if !visited[v] {
children += 1;
dfs_ap(v, Some(u), adj, visited, disc, low, timer, is_ap);
if low[v] < low[u] {
low[u] = low[v];
}
if parent.is_none() && children > 1 {
is_ap[u] = true;
}
if parent.is_some() && low[v] >= disc[u] {
is_ap[u] = true;
}
} else if Some(v) != parent && disc[v] < low[u] {
low[u] = disc[v];
}
}
}
for u in 0..n {
if !visited[u] {
dfs_ap(
u,
None,
&adj,
&mut visited,
&mut disc,
&mut low,
&mut timer,
&mut is_articulation,
);
}
}
let mut centrality = [0.0f32; MAX_N];
let mut base_node_val = [0.0f32; MAX_N];
let mut ap_eligible = [false; MAX_N];
let max_deg = deg[..n].iter().copied().max().unwrap_or(1).max(1) as f32;
for u in 0..n {
let mut inv_dist_sum = 0.0f32;
for (v, &d) in dist[u].iter().enumerate().take(n) {
if u != v && d != 255 {
inv_dist_sum += 1.0 / (d as f32);
}
}
let closeness = if n > 1 {
inv_dist_sum / ((n - 1) as f32)
} else {
0.0
};
let deg_norm = (deg[u] as f32) / max_deg;
let two_hop_norm = (two_hop[u] as f32) / (n.max(1) as f32);
let ap_bonus = if is_articulation[u] { 0.30 } else { 0.0 };
centrality[u] = 0.45 * deg_norm + 0.30 * closeness + 0.25 * two_hop_norm + ap_bonus;
base_node_val[u] = 1.0 + 0.55 * (deg[u] as f32) + 1.8 * centrality[u];
ap_eligible[u] = is_articulation[u] && comp_size[u] >= 4;
}
Graph {
n,
adj,
adj_mask,
deg,
two_hop,
dist,
ap_eligible,
centrality,
base_node_val,
comp_id,
single_comp: cid <= 1,
my_start: 0,
opp_start: 0,
midline_weight: [0.5f32; MAX_N],
initialized_starts: false,
}
}
fn init_starts_from_state(&mut self, state: &State) {
if self.initialized_starts {
return;
}
let mut ms = None;
let mut os = None;
for u in 0..self.n {
if state.my_units[u] > 0 && ms.is_none() {
ms = Some(u);
}
if state.other_units[u] > 0 && os.is_none() {
os = Some(u);
}
}
if let (Some(m), Some(o)) = (ms, os) {
self.my_start = m;
self.opp_start = o;
self.initialized_starts = true;
for u in 0..self.n {
let dm = self.dist[m][u];
let do_ = self.dist[o][u];
if dm == 255 {
self.midline_weight[u] = 0.1;
} else if do_ == 255 {
self.midline_weight[u] = 0.35;
} else {
let diff = (dm as i32 - do_ as i32).abs();
let border = match diff {
0 => 1.0,
1 => 0.85,
2 => 0.65,
_ => 0.40,
};
let start_d = self.dist[m][o] as i32;
let on_corridor = if start_d < 255 && (dm as i32 + do_ as i32) <= start_d + 1 {
0.25
} else {
0.0
};
self.midline_weight[u] = border + on_corridor;
}
}
}
}
}
#[derive(Clone, Copy, Debug, Default)]
struct TolModel {
per_unit: bool,
regen: i8,
observed_decay: bool,
}
#[derive(Clone)]
struct State {
n: usize,
my_units: [i16; MAX_N],
other_units: [i16; MAX_N],
my_tol: [i8; MAX_N],
other_tol: [i8; MAX_N],
can_assign: u128,
opp_can_assign: u128,
}
impl State {
fn from_turn_input(
graph: &Graph,
my_units: [i16; MAX_N],
my_tol: [i8; MAX_N],
other_units: [i16; MAX_N],
other_tol: [i8; MAX_N],
can_assign: u128,
) -> Self {
let n = graph.n;
let mut opp_ctrl = 0u128;
for u in 0..n {
if other_units[u] > my_units[u] {
opp_ctrl |= 1u128 << u;
}
}
let mut opp_can_assign = 0u128;
for u in 0..n {
let accessible = other_units[u] > 0 || (graph.adj_mask[u] & opp_ctrl) != 0;
if accessible && other_tol[u] > 0 {
opp_can_assign |= 1u128 << u;
}
}
State {
n,
my_units,
other_units,
my_tol,
other_tol,
can_assign,
opp_can_assign,
}
}
fn flipped(&self) -> Self {
State {
n: self.n,
my_units: self.other_units,
other_units: self.my_units,
my_tol: self.other_tol,
other_tol: self.my_tol,
can_assign: self.opp_can_assign,
opp_can_assign: self.can_assign,
}
}
#[inline]
fn control_masks(&self) -> (u128, u128) {
let mut my_ctrl = 0u128;
let mut opp_ctrl = 0u128;
for u in 0..self.n {
let mu = self.my_units[u];
let ou = self.other_units[u];
if mu > ou {
my_ctrl |= 1u128 << u;
} else if ou > mu {
opp_ctrl |= 1u128 << u;
}
}
(my_ctrl, opp_ctrl)
}
#[inline]
fn total_units(&self) -> (i32, i32) {
let mut my_sum = 0i32;
let mut opp_sum = 0i32;
for u in 0..self.n {
my_sum += self.my_units[u] as i32;
opp_sum += self.other_units[u] as i32;
}
(my_sum, opp_sum)
}
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Action {
placements: [u8; 5],
prop: Option<u8>,
}
impl Action {
fn new(mut placements: [u8; 5], prop: Option<u8>) -> Self {
placements.sort_unstable();
Action { placements, prop }
}
fn passive() -> Self {
Action {
placements: [255; 5],
prop: None,
}
}
#[inline]
fn is_passive(&self) -> bool {
self.placements[0] == 255
}
}
#[inline]
fn update_ctrl_bit(my_ctrl: &mut u128, opp_ctrl: &mut u128, u: usize, mu: i16, ou: i16) {
let bit = 1u128 << u;
if mu > ou {
*my_ctrl |= bit;
*opp_ctrl &= !bit;
} else if ou > mu {
*my_ctrl &= !bit;
*opp_ctrl |= bit;
} else {
*my_ctrl &= !bit;
*opp_ctrl &= !bit;
}
}
fn simulate_turn(
graph: &Graph,
state: &State,
my_act: &Action,
opp_act: &Action,
tol_model: TolModel,
) -> State {
let my_len = if my_act.is_passive() { 0 } else { 5 };
simulate_turn_partial(graph, state, my_act, my_len, opp_act, tol_model)
}
fn simulate_turn_partial(
graph: &Graph,
state: &State,
my_act: &Action,
my_len: usize,
opp_act: &Action,
tol_model: TolModel,
) -> State {
let n = state.n;
let mut next = state.clone();
let mut my_placed_mask = 0u128;
let mut opp_placed_mask = 0u128;
for &p in &my_act.placements[..my_len] {
let u = p as usize;
if u < n {
next.my_units[u] += 1;
let bit = 1u128 << u;
if tol_model.per_unit {
if next.my_tol[u] > 0 {
next.my_tol[u] -= 1;
}
} else if (my_placed_mask & bit) == 0 && next.my_tol[u] > 0 {
next.my_tol[u] -= 1;
}
my_placed_mask |= bit;
}
}
if !opp_act.is_passive() {
for &p in &opp_act.placements {
let u = p as usize;
if u < n {
next.other_units[u] += 1;
let bit = 1u128 << u;
if tol_model.per_unit {
if next.other_tol[u] > 0 {
next.other_tol[u] -= 1;
}
} else if (opp_placed_mask & bit) == 0 && next.other_tol[u] > 0 {
next.other_tol[u] -= 1;
}
opp_placed_mask |= bit;
}
}
}
if let Some(p) = my_act.prop {
let u = p as usize;
let pre_ok = if ALLOW_SAME_TURN_PROPAGATION {
u < n && can_propagate_units(next.my_units[u], next.other_units[u])
} else {
u < n
&& can_propagate_units(state.my_units[u], state.other_units[u])
&& next.my_units[u] >= 5
};
if pre_ok {
next.my_units[u] -= 5;
for &v in &graph.adj[u] {
next.my_units[v] += 1;
}
}
}
if let Some(p) = opp_act.prop {
let u = p as usize;
let pre_ok = if ALLOW_SAME_TURN_PROPAGATION {
u < n && can_propagate_units(next.other_units[u], next.my_units[u])
} else {
u < n
&& can_propagate_units(state.other_units[u], state.my_units[u])
&& next.other_units[u] >= 5
};
if pre_ok {
next.other_units[u] -= 5;
for &v in &graph.adj[u] {
next.other_units[v] += 1;
}
}
}
let (my_ctrl, opp_ctrl) = next.control_masks();
let mut post_my_ctrl = 0u128;
let mut post_opp_ctrl = 0u128;
let regen = tol_model.regen;
for u in 0..n {
let mask = graph.adj_mask[u];
let my_nbr = (mask & my_ctrl).count_ones();
let opp_nbr = (mask & opp_ctrl).count_ones();
if opp_nbr > my_nbr && next.my_units[u] > 0 {
next.my_units[u] -= 1;
} else if my_nbr > opp_nbr && next.other_units[u] > 0 {
next.other_units[u] -= 1;
}
if regen > 0 {
let bit = 1u128 << u;
if (my_placed_mask & bit) == 0 && next.my_tol[u] < 5 {
next.my_tol[u] = (next.my_tol[u] + regen).min(5);
}
if (opp_placed_mask & bit) == 0 && next.other_tol[u] < 5 {
next.other_tol[u] = (next.other_tol[u] + regen).min(5);
}
}
let mu = next.my_units[u];
let ou = next.other_units[u];
if mu > ou {
post_my_ctrl |= 1u128 << u;
} else if ou > mu {
post_opp_ctrl |= 1u128 << u;
}
}
let mut my_can = 0u128;
let mut opp_can = 0u128;
for u in 0..n {
let mask = graph.adj_mask[u];
if next.my_tol[u] > 0 && (next.my_units[u] > 0 || (mask & post_my_ctrl) != 0) {
my_can |= 1u128 << u;
}
if next.other_tol[u] > 0 && (next.other_units[u] > 0 || (mask & post_opp_ctrl) != 0) {
opp_can |= 1u128 << u;
}
}
next.can_assign = my_can;
next.opp_can_assign = opp_can;
next
}
struct PreparedTurn {
n: usize,
my_units: [i16; MAX_N],
other_units: [i16; MAX_N],
my_tol: [i8; MAX_N],
other_tol: [i8; MAX_N],
base_my_ctrl: u128,
base_opp_ctrl: u128,
base_post_my_u: [i16; MAX_N],
base_post_opp_u: [i16; MAX_N],
base_post_my_tol: [i8; MAX_N],
base_post_my_ctrl: u128,
base_post_opp_ctrl: u128,
base_my_units_sum: i32,
base_opp_units_sum: i32,
my_prop_eligible: u128,
tol_model: TolModel,
}
impl PreparedTurn {
fn new(
graph: &Graph,
state: &State,
fixed_prop: Option<u8>,
opp_act: &Action,
tol_model: TolModel,
) -> Self {
let n = state.n;
let mut my_units = state.my_units;
let mut other_units = state.other_units;
let my_tol = state.my_tol;
let mut other_tol = state.other_tol;
let mut my_prop_eligible = 0u128;
let mut bit = 1u128;
for u in 0..n {
if can_propagate_units(state.my_units[u], state.other_units[u]) {
my_prop_eligible |= bit;
}
bit <<= 1;
}
let mut opp_placed_mask = 0u128;
if !opp_act.is_passive() {
for &p in &opp_act.placements {
let u = p as usize;
if u < n {
other_units[u] += 1;
let b = 1u128 << u;
if tol_model.per_unit {
if other_tol[u] > 0 {
other_tol[u] -= 1;
}
} else if (opp_placed_mask & b) == 0 && other_tol[u] > 0 {
other_tol[u] -= 1;
}
opp_placed_mask |= b;
}
}
}
if tol_model.regen > 0 {
let mut b = 1u128;
for tol in other_tol.iter_mut().take(n) {
if (opp_placed_mask & b) == 0 && *tol < 5 {
*tol = (*tol + tol_model.regen).min(5);
}
b <<= 1;
}
}
if let Some(p) = fixed_prop {
let u = p as usize;
if u < n && (my_prop_eligible & (1u128 << u)) != 0 {
my_units[u] -= 5;
for &v in &graph.adj[u] {
my_units[v] += 1;
}
}
}
if let Some(p) = opp_act.prop {
let u = p as usize;
if u < n && can_propagate_units(state.other_units[u], state.my_units[u]) {
other_units[u] -= 5;
for &v in &graph.adj[u] {
other_units[v] += 1;
}
}
}
let mut base_my_ctrl = 0u128;
let mut base_opp_ctrl = 0u128;
let mut b = 1u128;
for u in 0..n {
let mu = my_units[u];
let ou = other_units[u];
if mu > ou {
base_my_ctrl |= b;
} else if ou > mu {
base_opp_ctrl |= b;
}
b <<= 1;
}
let mut base_post_my_u = my_units;
let mut base_post_opp_u = other_units;
let mut base_post_my_tol = my_tol;
let mut base_post_my_ctrl = 0u128;
let mut base_post_opp_ctrl = 0u128;
let mut base_my_units_sum = 0i32;
let mut base_opp_units_sum = 0i32;
let regen = tol_model.regen;
let mut b = 1u128;
for u in 0..n {
let mask = graph.adj_mask[u];
let my_nbr = (mask & base_my_ctrl).count_ones();
let opp_nbr = (mask & base_opp_ctrl).count_ones();
let mut mu = base_post_my_u[u];
let mut ou = base_post_opp_u[u];
if opp_nbr > my_nbr && mu > 0 {
mu -= 1;
base_post_my_u[u] = mu;
} else if my_nbr > opp_nbr && ou > 0 {
ou -= 1;
base_post_opp_u[u] = ou;
}
if regen > 0 && base_post_my_tol[u] < 5 {
base_post_my_tol[u] = (base_post_my_tol[u] + regen).min(5);
}
base_my_units_sum += mu as i32;
base_opp_units_sum += ou as i32;
if mu > ou {
base_post_my_ctrl |= b;
} else if ou > mu {
base_post_opp_ctrl |= b;
}
b <<= 1;
}
PreparedTurn {
n,
my_units,
other_units,
my_tol,
other_tol,
base_my_ctrl,
base_opp_ctrl,
base_post_my_u,
base_post_opp_u,
base_post_my_tol,
base_post_my_ctrl,
base_post_opp_ctrl,
base_my_units_sum,
base_opp_units_sum,
my_prop_eligible,
tol_model,
}
}
#[inline]
fn eval_placements(
&self,
graph: &Graph,
my_placements: &[u8],
extra_prop: Option<u8>,
next_turn: usize,
max_turns: usize,
) -> f32 {
let n = self.n;
let mut post_my_u = self.base_post_my_u;
let mut post_opp_u = self.base_post_opp_u;
let mut post_my_tol = self.base_post_my_tol;
let mut my_ctrl = self.base_my_ctrl;
let mut opp_ctrl = self.base_opp_ctrl;
let mut dirty_units = 0u128;
let mut my_placed_mask = 0u128;
for &p in my_placements {
let u = p as usize;
if u < n {
let bit = 1u128 << u;
if (dirty_units & bit) == 0 {
post_my_u[u] = self.my_units[u];
post_my_tol[u] = self.my_tol[u];
dirty_units |= bit;
}
post_my_u[u] += 1;
if self.tol_model.per_unit {
if post_my_tol[u] > 0 {
post_my_tol[u] -= 1;
}
} else if (my_placed_mask & bit) == 0 && post_my_tol[u] > 0 {
post_my_tol[u] -= 1;
}
my_placed_mask |= bit;
update_ctrl_bit(&mut my_ctrl, &mut opp_ctrl, u, post_my_u[u], self.other_units[u]);
}
}
if let Some(p) = extra_prop {
let u = p as usize;
if u < n && (self.my_prop_eligible & (1u128 << u)) != 0 {
let ubit = 1u128 << u;
if (dirty_units & ubit) == 0 {
post_my_u[u] = self.my_units[u];
dirty_units |= ubit;
}
post_my_u[u] -= 5;
update_ctrl_bit(&mut my_ctrl, &mut opp_ctrl, u, post_my_u[u], self.other_units[u]);
for &v in &graph.adj[u] {
let vbit = 1u128 << v;
if (dirty_units & vbit) == 0 {
post_my_u[v] = self.my_units[v];
dirty_units |= vbit;
}
post_my_u[v] += 1;
update_ctrl_bit(&mut my_ctrl, &mut opp_ctrl, v, post_my_u[v], self.other_units[v]);
}
}
}
let mut changed_ctrl = (my_ctrl ^ self.base_my_ctrl) | (opp_ctrl ^ self.base_opp_ctrl);
let mut dirty_attr = dirty_units;
while changed_ctrl != 0 {
let v = changed_ctrl.trailing_zeros() as usize;
changed_ctrl &= changed_ctrl - 1;
dirty_attr |= graph.adj_mask[v];
}
let mut post_my_ctrl = self.base_post_my_ctrl;
let mut post_opp_ctrl = self.base_post_opp_ctrl;
let mut my_units_sum = self.base_my_units_sum;
let mut opp_units_sum = self.base_opp_units_sum;
while dirty_attr != 0 {
let u = dirty_attr.trailing_zeros() as usize;
dirty_attr &= dirty_attr - 1;
let bit = 1u128 << u;
let mask = graph.adj_mask[u];
let my_nbr = (mask & my_ctrl).count_ones();
let opp_nbr = (mask & opp_ctrl).count_ones();
let mut mu = if (dirty_units & bit) != 0 {
post_my_u[u]
} else {
self.my_units[u]
};
let mut ou = self.other_units[u];
if opp_nbr > my_nbr && mu > 0 {
mu -= 1;
} else if my_nbr > opp_nbr && ou > 0 {
ou -= 1;
}
my_units_sum += (mu - self.base_post_my_u[u]) as i32;
opp_units_sum += (ou - self.base_post_opp_u[u]) as i32;
post_my_u[u] = mu;
post_opp_u[u] = ou;
update_ctrl_bit(&mut post_my_ctrl, &mut post_opp_ctrl, u, mu, ou);
}
let opp_comp_mask = if graph.single_comp {
if opp_units_sum > 0 { 1u128 } else { 0u128 }
} else {
let mut m = 0u128;
for u in 0..n {
if post_opp_u[u] > 0 {
m |= 1u128 << graph.comp_id[u];
}
}
m
};
evaluate_post_arrays(
graph,
n,
&post_my_u,
&post_opp_u,
&post_my_tol,
&self.other_tol,
post_my_ctrl,
post_opp_ctrl,
my_units_sum,
opp_units_sum,
opp_comp_mask,
next_turn,
max_turns,
)
}
}
fn evaluate_state(graph: &Graph, state: &State, next_turn: usize, max_turns: usize) -> f32 {
let n = state.n;
let mut my_ctrl_mask = 0u128;
let mut opp_ctrl_mask = 0u128;
let mut my_units_sum = 0i32;
let mut opp_units_sum = 0i32;
let mut opp_comp_mask = 0u128;
let mut bit = 1u128;
for u in 0..n {
let mu = state.my_units[u];
let ou = state.other_units[u];
my_units_sum += mu as i32;
opp_units_sum += ou as i32;
if mu > ou {
my_ctrl_mask |= bit;
} else if ou > mu {
opp_ctrl_mask |= bit;
}
if !graph.single_comp && ou > 0 {
opp_comp_mask |= 1u128 << graph.comp_id[u];
}
bit <<= 1;
}
if graph.single_comp && opp_units_sum > 0 {
opp_comp_mask = 1u128;
}
evaluate_post_arrays(
graph,
n,
&state.my_units,
&state.other_units,
&state.my_tol,
&state.other_tol,
my_ctrl_mask,
opp_ctrl_mask,
my_units_sum,
opp_units_sum,
opp_comp_mask,
next_turn,
max_turns,
)
}
#[allow(clippy::too_many_arguments)]
fn evaluate_post_arrays(
graph: &Graph,
n: usize,
my_units: &[i16; MAX_N],
other_units: &[i16; MAX_N],
my_tol: &[i8; MAX_N],
other_tol: &[i8; MAX_N],
my_ctrl_mask: u128,
opp_ctrl_mask: u128,
my_units_sum: i32,
opp_units_sum: i32,
opp_comp_mask: u128,
next_turn: usize,
max_turns: usize,
) -> f32 {
let my_ctrl = my_ctrl_mask.count_ones() as i32;
let opp_ctrl = opp_ctrl_mask.count_ones() as i32;
if my_units_sum == 0 {
return -1_000_000.0;
}
if my_ctrl as usize == n {
return 1_000_000.0 + (my_units_sum as f32);
}
if opp_units_sum == 0 {
return 900_000.0 + (my_ctrl as f32) * 100.0;
}
if opp_ctrl as usize == n {
return -900_000.0;
}
let turns_left = max_turns.saturating_sub(next_turn);
let ctrl_diff = (my_ctrl - opp_ctrl) as f32;
let unit_diff = (my_units_sum - opp_units_sum) as f32;
if turns_left == 0 {
let win_bonus = if my_ctrl > opp_ctrl {
250_000.0
} else if my_ctrl < opp_ctrl {
-250_000.0
} else {
0.0
};
return win_bonus + ctrl_diff * 5000.0 + unit_diff * 25.0;
}
let progress = (next_turn as f32 / (max_turns.max(1) as f32)).clamp(0.0, 1.0);
let future_scale = (turns_left as f32 / 8.0).min(1.0);
let early_scale = (1.0 - progress).clamp(0.0, 1.0);
let mut score = 0.0f32;
if my_units_sum <= 3 {
score -= (4 - my_units_sum) as f32 * 40_000.0;
} else if my_units_sum <= 5 {
score -= (6 - my_units_sum) as f32 * 600.0;
}
let w_ctrl = 135.0 + 380.0 * progress * progress;
score += ctrl_diff * w_ctrl;
let w_units = 20.0 * (0.35 + 0.65 * early_scale);
score += unit_diff * w_units;
let bleed_pen = 26.0 + 14.0 * future_scale;
let opp_bleed_bonus = 22.0 + 12.0 * future_scale;
let ctrl_loss_pen = 28.0 + 16.0 * progress;
let opp_ctrl_loss_bonus = 22.0 + 12.0 * progress;
let strat_mult = 14.0 * future_scale + 4.0;
let threat1_mult = 0.5 + 0.5 * progress;
let prop_scale = 0.4 + 0.6 * future_scale;
let mid_scale = 0.9 * early_scale;
let overstack_scale = 3.5 * early_scale;
let low_units_die_pen = if my_units_sum <= 4 { 4032.0 } else { 32.0 };
let mut my_frontier_val = 0.0f32;
let mut opp_frontier_val = 0.0f32;
let mut strat_score = 0.0f32;
let mut attrition_score = 0.0f32;
let mut threat_score = 0.0f32;
let mut prop_score = 0.0f32;
let mut tol_score = 0.0f32;
let mut margin_score = 0.0f32;
let mut my_can_count = 0i32;
let mut opp_can_count = 0i32;
let single_comp = graph.single_comp;
let single_contested = opp_units_sum > 0;
for u in 0..n {
let mu = my_units[u];
let ou = other_units[u];
let deg_u8 = graph.deg[u];
let deg = deg_u8 as f32;
let mask = graph.adj_mask[u];
let my_nbr = (mask & my_ctrl_mask).count_ones() as i32;
let opp_nbr = (mask & opp_ctrl_mask).count_ones() as i32;
let ap_bonus = if graph.ap_eligible[u]
&& (if single_comp {
single_contested
} else {
(opp_comp_mask & (1u128 << graph.comp_id[u])) != 0
}) {
1.2
} else {
0.0
};
let node_val = graph.base_node_val[u] + ap_bonus + graph.midline_weight[u] * mid_scale;
let my_access = my_tol[u] > 0 && (mu > 0 || my_nbr > 0);
let opp_access = other_tol[u] > 0 && (ou > 0 || opp_nbr > 0);
if my_access {
my_can_count += 1;
}
if opp_access {
opp_can_count += 1;
}
if mu > 0 && opp_nbr > my_nbr {
attrition_score -= bleed_pen;
if mu == 1 {
attrition_score -= low_units_die_pen;
} else if mu > ou && mu - ou == 1 {
attrition_score -= ctrl_loss_pen;
}
}
if ou > 0 && my_nbr > opp_nbr {
attrition_score += opp_bleed_bonus;
if ou == 1 {
attrition_score += 24.0;
} else if ou > mu && ou - mu == 1 {
attrition_score += opp_ctrl_loss_bonus;
}
}
if mu > ou {
strat_score += node_val * strat_mult;
let margin = (mu - ou) as f32;
if opp_access {
let eff_margin = margin.min(4.0);
margin_score += eff_margin * (7.5 + 3.0 * deg.min(6.0));
if mu - ou == 1 {
threat_score -= (22.0 + 6.0 * deg) * threat1_mult;
} else if mu - ou == 2 {
threat_score -= 8.0 + 2.0 * deg;
}
} else {
if mu > 1 && deg_u8 < 4 {
margin_score -= ((mu - 1).min(5) as f32) * overstack_scale;
}
}
if opp_access && turns_left >= 3 {
tol_score += (my_tol[u] as f32) * (1.2 + 0.4 * deg);
}
} else if ou > mu {
strat_score -= node_val * strat_mult;
if my_access {
let flip_cost = ou - mu + 1;
if flip_cost <= 2 {
threat_score += (16.0 + 4.0 * deg) * future_scale;
} else if flip_cost == 3 {
threat_score += 6.0 * future_scale;
}
}
} else if mu > 0 {
if my_access {
threat_score += (8.0 + 2.0 * deg) * future_scale;
}
if opp_access {
threat_score -= (6.0 + 2.0 * deg) * future_scale;
}
} else {
if my_access {
my_frontier_val += node_val;
}
if opp_access {
opp_frontier_val += node_val;
}
}
if turns_left >= 1 && deg_u8 >= 3 {
if can_propagate_units(mu, ou) {
let net_units = (deg_u8 as i32) - 5;
let useful_nbrs = count_useful_prop_neighbors_arrays(
graph,
my_units,
other_units,
my_tol,
other_tol,
u,
true,
) as f32;
let keep_hub_bonus = if mu >= ou + 6 { 10.0 } else { 0.0 };
let value = (net_units as f32) * 18.0 + useful_nbrs * 16.0 + keep_hub_bonus;
if value > 0.0 {
prop_score += value * prop_scale;
}
} else if mu >= 3 && turns_left >= 2 && deg_u8 >= 5 && my_access {
let useful_nbrs = count_useful_prop_neighbors_arrays(
graph,
my_units,
other_units,
my_tol,
other_tol,
u,
true,
);
if useful_nbrs >= 2 || deg_u8 >= 6 {
let net_units = (deg_u8 as i32) - 5;
prop_score += (mu as f32) * (4.0 + (net_units as f32) * 3.5) * future_scale;
}
}
if can_propagate_units(ou, mu) {
let net_units = (deg_u8 as i32) - 5;
let useful_nbrs = count_useful_prop_neighbors_arrays(
graph,
my_units,
other_units,
my_tol,
other_tol,
u,
false,
) as f32;
let value = (net_units as f32) * 18.0 + useful_nbrs * 15.0;
if value > 0.0 {
prop_score -= value * prop_scale;
}
}
}
}
let w_frontier = 12.0 * future_scale * (0.4 + 0.6 * early_scale);
let w_access = 6.5 * future_scale;
score += strat_score;
score += attrition_score;
score += threat_score;
score += prop_score;
score += tol_score;
score += margin_score;
score += (my_frontier_val - opp_frontier_val) * w_frontier;
score += ((my_can_count - opp_can_count) as f32) * w_access;
if my_can_count == 0 && turns_left > 0 {
score -= 5_000.0;
}
score
}
#[inline]
fn count_useful_prop_neighbors_arrays(
graph: &Graph,
my_units: &[i16; MAX_N],
other_units: &[i16; MAX_N],
my_tol: &[i8; MAX_N],
other_tol: &[i8; MAX_N],
u: usize,
for_me: bool,
) -> u32 {
let mut cnt = 0u32;
for &v in &graph.adj[u] {
let (mine, theirs, tol) = if for_me {
(my_units[v], other_units[v], my_tol[v])
} else {
(other_units[v], my_units[v], other_tol[v])
};
if mine == theirs || mine + 1 == theirs || tol == 0 {
cnt += 1;
}
}
cnt
}
#[inline]
fn count_useful_prop_neighbors(graph: &Graph, state: &State, u: usize, for_me: bool) -> u32 {
count_useful_prop_neighbors_arrays(
graph,
&state.my_units,
&state.other_units,
&state.my_tol,
&state.other_tol,
u,
for_me,
)
}
fn legal_planets(state: &State) -> Vec<usize> {
let mut res = Vec::with_capacity(state.n);
let mut mask = state.can_assign;
while mask != 0 {
let u = mask.trailing_zeros() as usize;
if u < state.n {
res.push(u);
}
mask &= mask - 1;
}
if res.is_empty() {
for (u, &units) in state.my_units.iter().enumerate().take(state.n) {
if units > 0 {
res.push(u);
}
}
}
if res.is_empty() && state.n > 0 {
res.push(0);
}
res
}
fn per_planet_cap(state: &State, cands: &[usize], tol_model: TolModel) -> [u8; MAX_N] {
let mut cap = [5u8; MAX_N];
if tol_model.per_unit || !tol_model.observed_decay {
let total_tol: i32 = cands.iter().map(|&u| state.my_tol[u].max(0) as i32).sum();
if total_tol >= 5 {
for &u in cands {
cap[u] = state.my_tol[u].clamp(0, 5) as u8;
}
}
}
cap
}
fn eligible_propagations(graph: &Graph, state: &State, turn_start_my_units: &[i16; MAX_N]) -> Vec<usize> {
let mut props = Vec::new();
for u in 0..state.n {
let units_ok = if ALLOW_SAME_TURN_PROPAGATION {
can_propagate_units(state.my_units[u], state.other_units[u])
} else {
can_propagate_units(turn_start_my_units[u], state.other_units[u])
};
if units_ok && graph.deg[u] >= 1 {
props.push(u);
}
}
props.sort_by(|&a, &b| {
let keep_a = if state.my_units[a] - 5 > state.other_units[a] { 3 } else { 0 };
let keep_b = if state.my_units[b] - 5 > state.other_units[b] { 3 } else { 0 };
let sa = (graph.deg[a] as i32) * 3
+ (count_useful_prop_neighbors(graph, state, a, true) as i32) * 4
+ keep_a;
let sb = (graph.deg[b] as i32) * 3
+ (count_useful_prop_neighbors(graph, state, b, true) as i32) * 4
+ keep_b;
sb.cmp(&sa)
});
props
}
fn select_top_candidates(
graph: &Graph,
state: &State,
legal: &[usize],
cap: &[u8; MAX_N],
turn: usize,
max_turns: usize,
max_cands: usize,
) -> Vec<usize> {
if legal.len() <= max_cands {
return legal.to_vec();
}
let (my_ctrl, opp_ctrl) = state.control_masks();
let (my_total, _) = state.total_units();
let turns_left = max_turns.saturating_sub(turn);
let early_scale = (1.0 - (turn as f32 / max_turns.max(1) as f32)).clamp(0.0, 1.0);
let mut scored: Vec<(f32, usize)> = legal
.iter()
.map(|&u| {
let cap_u = cap[u] as i16;
if cap_u == 0 {
return (-1000.0, u);
}
let mu = state.my_units[u];
let ou = state.other_units[u];
let deg = graph.deg[u] as f32;
let mask = graph.adj_mask[u];
let my_nbr = (mask & my_ctrl).count_ones() as i32;
let opp_nbr = (mask & opp_ctrl).count_ones() as i32;
let opp_access = (state.opp_can_assign & (1u128 << u)) != 0;
let mut s = graph.centrality[u] * 30.0
+ deg * 8.0
+ graph.midline_weight[u] * 25.0 * early_scale;
if mu == 0 && ou == 0 {
s += 120.0 + (graph.two_hop[u] as f32) * 2.5 * early_scale;
let adj_opp_units = (mask & opp_ctrl).count_ones() as f32;
s += adj_opp_units * 18.0;
} else if ou >= mu {
let flip_cost = ou - mu + 1;
if flip_cost > cap_u {
if ou - mu == 1 && cap_u >= 1 {
s += 15.0; // Can at best tie (useful only if attrition finishes it)
} else {
s -= 50.0;
}
} else if flip_cost == 1 {
s += 165.0; // Instant tie-breaker flip!
} else if flip_cost == 2 {
s += 135.0; // Cheap +2 territory swing!
} else if flip_cost <= 5 {
s += 110.0 / (flip_cost as f32) + deg * 10.0;
} else {
s -= 40.0;
}
} else {
let margin = mu - ou;
if opp_nbr > my_nbr {
s += if mu == 1 || margin == 1 { 150.0 } else { 85.0 };
}
if opp_access && margin <= 2 {
s += 115.0 - (margin as f32) * 20.0;
} else if opp_access && margin <= 4 {
s += 45.0;
}
if deg >= 4.0 && mu < 5 && turns_left >= 2 {
let hub_scale = if mu + cap_u >= 5 { 1.0 } else { 0.45 };
s += (65.0 + (deg - 4.0) * 22.0 + (mu as f32) * 8.0) * hub_scale;
}
if my_total <= 5 && my_nbr >= opp_nbr {
s += 220.0;
}
}
(s, u)
})
.collect();
scored.sort_by(|a, b| cmp_f32_desc(a.0, b.0));
scored.into_iter().take(max_cands).map(|(_, u)| u).collect()
}
fn find_immediate_wins(
graph: &Graph,
state: &State,
legal: &[usize],
cap: &[u8; MAX_N],
tol_model: TolModel,
) -> Vec<Action> {
let n = state.n;
let mut prop_options: Vec<Option<u8>> = vec![None];
for u in eligible_propagations(graph, state, &state.my_units) {
prop_options.push(Some(u as u8));
}
let mut opp_prop_threat_mask = 0u128;
for u in 0..n {
if can_propagate_units(state.other_units[u], state.my_units[u]) && graph.deg[u] >= 1 {
opp_prop_threat_mask |= graph.adj_mask[u];
}
}
let mut wins = Vec::new();
for prop in prop_options {
let mut units = state.my_units;
if let Some(p) = prop {
let pu = p as usize;
if !can_propagate_units(units[pu], state.other_units[pu]) {
continue;
}
units[pu] -= 5;
for &v in &graph.adj[pu] {
units[v] += 1;
}
}
let mut needed_total = 0i32;
let mut placements = Vec::with_capacity(5);
let mut possible = true;
for u in 0..n {
if units[u] <= state.other_units[u] {
let need = (state.other_units[u] - units[u] + 1) as i32;
if (state.can_assign & (1u128 << u)) == 0 || need > (cap[u] as i32) {
possible = false;
break;
}
needed_total += need;
if needed_total > 5 {
possible = false;
break;
}
for _ in 0..need {
placements.push(u as u8);
}
}
}
if possible {
let mut placed_cnt = [0u8; MAX_N];
for &p in &placements {
placed_cnt[p as usize] += 1;
}
while placements.len() < 5 {
let mut best_fill = None;
let mut best_score = -1e9f32;
for &u in legal {
if placed_cnt[u] < cap[u] {
let bit = 1u128 << u;
let opp_access = (state.opp_can_assign & bit) != 0;
let prop_threat = (opp_prop_threat_mask & bit) != 0;
let margin = (units[u] + placed_cnt[u] as i16) - state.other_units[u];
let sc = if opp_access {
let eff_margin = margin - if prop_threat { 1 } else { 0 };
100.0 - (eff_margin as f32) * 10.0 + if prop_threat { 5.0 } else { 0.0 }
} else if prop_threat {
40.0 - (margin as f32) * 10.0
} else {
1.0
};
if sc > best_score {
best_score = sc;
best_fill = Some(u);
}
}
}
if let Some(u) = best_fill {
placements.push(u as u8);
placed_cnt[u] += 1;
} else {
possible = false;
break;
}
}
if possible && placements.len() == 5 {
let act = Action::new(
[
placements[0],
placements[1],
placements[2],
placements[3],
placements[4],
],
prop,
);
let after = simulate_turn(graph, state, &act, &Action::passive(), tol_model);
let (my_ctrl, _) = after.control_masks();
if my_ctrl.count_ones() as usize == n {
wins.push(act);
}
}
}
}
wins
}
#[derive(Clone, Copy)]
struct SearchConfig {
opp_cands: usize,
opp_beam_width: usize,
opp_prop_width: usize,
main_cands: usize,
main_beam_width: usize,
aux_cands: usize,
max_prop_beams: usize,
prop_beam_width: usize,
passive_beam_width: usize,
polish_cands: usize,
rerank_base: usize,
rerank_limit: usize,
fast_greedy_cands: usize,
}
impl SearchConfig {
fn for_map(n: usize, turn: usize) -> Self {
if n <= 40 {
SearchConfig {
opp_cands: 14,
opp_beam_width: 20,
opp_prop_width: 12,
main_cands: 22,
main_beam_width: if turn == 0 { 96 } else { 68 },
aux_cands: 22,
max_prop_beams: 4,
prop_beam_width: 28,
passive_beam_width: 24,
polish_cands: 14,
rerank_base: 8,
rerank_limit: 10,
fast_greedy_cands: 10,
}
} else if n <= 65 {
SearchConfig {
opp_cands: 16,
opp_beam_width: 24,
opp_prop_width: 12,
main_cands: 26,
main_beam_width: if turn == 0 { 104 } else { 72 },
aux_cands: 20,
max_prop_beams: 3,
prop_beam_width: 26,
passive_beam_width: 22,
polish_cands: 16,
rerank_base: 7,
rerank_limit: 9,
fast_greedy_cands: 9,
}
} else {
SearchConfig {
opp_cands: 16,
opp_beam_width: 22,
opp_prop_width: 12,
main_cands: 26,
main_beam_width: if turn == 0 { 104 } else { 68 },
aux_cands: 18,
max_prop_beams: 3,
prop_beam_width: 22,
passive_beam_width: 20,
polish_cands: 15,
rerank_base: 6,
rerank_limit: 8,
fast_greedy_cands: 8,
}
}
}
}
#[derive(Clone, Copy)]
struct PartialPlacement {
placements: [u8; 5],
len: u8,
last_idx: u8,
score: f32,
}
#[inline]
fn placed_count(placements: &[u8; 5], len: usize, u: u8) -> u8 {
let mut c = 0u8;
for &p in &placements[..len] {
if p == u {
c += 1;
}
}
c
}
#[allow(clippy::too_many_arguments)]
fn beam_search_placements(
graph: &Graph,
state: &State,
cands: &[usize],
cap: &[u8; MAX_N],
fixed_prop: Option<u8>,
opp_act: &Action,
turn: usize,
max_turns: usize,
tol_model: TolModel,
beam_width: usize,
deadline: Instant,
) -> Vec<(f32, Action)> {
if cands.is_empty() {
return Vec::new();
}
let prepared = if !ALLOW_SAME_TURN_PROPAGATION {
Some(PreparedTurn::new(graph, state, fixed_prop, opp_act, tol_model))
} else {
None
};
let mut beam = vec![PartialPlacement {
placements: [cands[0] as u8; 5],
len: 0,
last_idx: 0,
score: 0.0,
}];
for step in 0..5 {
let timed_out = Instant::now() >= deadline && step > 0;
if timed_out {
beam.truncate(4);
}
let mut next_beam = Vec::with_capacity(if timed_out {
32
} else {
beam.len() * cands.len()
});
for (ni, node) in beam.iter().enumerate() {
if !timed_out && (ni & 15) == 15 && Instant::now() >= deadline && !next_beam.is_empty() {
break;
}
let cur_len = node.len as usize;
let mut tried = 0usize;
for (ci, &u) in cands.iter().enumerate().skip(node.last_idx as usize) {
if placed_count(&node.placements, cur_len, u as u8) >= cap[u] {
continue;
}
if timed_out && tried >= 6 {
break;
}
tried += 1;
let mut child = *node;
child.placements[step] = u as u8;
child.len = (step + 1) as u8;
child.last_idx = ci as u8;
child.score = if let Some(ref prep) = prepared {
prep.eval_placements(graph, &child.placements[..=step], None, turn + 1, max_turns)
} else {
let tmp_act = Action {
placements: child.placements,
prop: fixed_prop,
};
let sim = simulate_turn_partial(
graph,
state,
&tmp_act,
step + 1,
opp_act,
tol_model,
);
evaluate_state(graph, &sim, turn + 1, max_turns)
};
next_beam.push(child);
}
}
if next_beam.is_empty() {
for node in beam.iter().take(4) {
let cur_len = node.len as usize;
for (ci, &u) in cands.iter().enumerate() {
if placed_count(&node.placements, cur_len, u as u8) >= cap[u] {
continue;
}
let mut child = *node;
child.placements[step] = u as u8;
child.len = (step + 1) as u8;
child.last_idx = ci as u8;
child.score = if let Some(ref prep) = prepared {
prep.eval_placements(
graph,
&child.placements[..=step],
None,
turn + 1,
max_turns,
)
} else {
let tmp_act = Action {
placements: child.placements,
prop: fixed_prop,
};
let sim = simulate_turn_partial(
graph,
state,
&tmp_act,
step + 1,
opp_act,
tol_model,
);
evaluate_state(graph, &sim, turn + 1, max_turns)
};
next_beam.push(child);
}
}
if next_beam.is_empty() {
break;
}
}
next_beam.sort_by(|a, b| cmp_f32_desc(a.score, b.score));
next_beam.truncate(if timed_out { 4 } else { beam_width });
beam = next_beam;
}
let mut results = Vec::with_capacity(beam.len());
for node in beam {
if node.len == 5 {
results.push((node.score, Action::new(node.placements, fixed_prop)));
}
}
results
}
#[allow(clippy::too_many_arguments)]
fn greedy_complete_with_prep(
graph: &Graph,
state: &State,
prepared: Option<&PreparedTurn>,
prefix: &[usize],
cands: &[usize],
cap: &[u8; MAX_N],
prop: Option<u8>,
opp_act: &Action,
turn: usize,
max_turns: usize,
tol_model: TolModel,
) -> Option<Action> {
let mut placements = [0u8; 5];
let mut counts = [0u8; MAX_N];
let mut len = 0usize;
for &u in prefix {
if len >= 5 || counts[u] >= cap[u] {
return None;
}
placements[len] = u as u8;
counts[u] += 1;
len += 1;
}
while len < 5 {
let mut best_u = None;
let mut best_sc = -1e18f32;
for &u in cands {
if counts[u] >= cap[u] {
continue;
}
placements[len] = u as u8;
let sc = if let Some(prep) = prepared {
prep.eval_placements(graph, &placements[..=len], None, turn + 1, max_turns)
} else {
let tmp_act = Action { placements, prop };
let sim =
simulate_turn_partial(graph, state, &tmp_act, len + 1, opp_act, tol_model);
evaluate_state(graph, &sim, turn + 1, max_turns)
};
if sc > best_sc {
best_sc = sc;
best_u = Some(u);
}
}
let u = best_u?;
placements[len] = u as u8;
counts[u] += 1;
len += 1;
}
Some(Action::new(placements, prop))
}
#[allow(clippy::too_many_arguments)]
fn greedy_complete(
graph: &Graph,
state: &State,
prefix: &[usize],
cands: &[usize],
cap: &[u8; MAX_N],
prop: Option<u8>,
opp_act: &Action,
turn: usize,
max_turns: usize,
tol_model: TolModel,
) -> Option<Action> {
let prepared = if !ALLOW_SAME_TURN_PROPAGATION {
Some(PreparedTurn::new(graph, state, prop, opp_act, tol_model))
} else {
None
};
greedy_complete_with_prep(
graph,
state,
prepared.as_ref(),
prefix,
cands,
cap,
prop,
opp_act,
turn,
max_turns,
tol_model,
)
}
#[allow(clippy::too_many_arguments)]
fn generate_bundle_actions(
graph: &Graph,
state: &State,
cands: &[usize],
cap: &[u8; MAX_N],
opp_act: &Action,
turn: usize,
max_turns: usize,
tol_model: TolModel,
deadline: Instant,
) -> Vec<Action> {
let mut out = Vec::new();
let turns_left = max_turns.saturating_sub(turn);
let (my_ctrl, opp_ctrl) = state.control_masks();
let prepared = if !ALLOW_SAME_TURN_PROPAGATION {
Some(PreparedTurn::new(graph, state, None, opp_act, tol_model))
} else {
None
};
let mut opp_after_units = state.other_units;
if !opp_act.is_passive() {
for &p in &opp_act.placements {
let u = p as usize;
if u < state.n {
opp_after_units[u] += 1;
}
}
}
if let Some(p) = opp_act.prop {
let u = p as usize;
if u < state.n && can_propagate_units(opp_after_units[u], state.my_units[u]) {
opp_after_units[u] -= 5;
for &v in &graph.adj[u] {
opp_after_units[v] += 1;
}
}
}
let mut atoms: Vec<(usize, usize)> = Vec::with_capacity(12);
let mut push_atom = |u: usize, cost: usize| {
if (2..=3).contains(&cost) && !atoms.iter().any(|&(au, ac)| au == u && ac == cost) {
atoms.push((u, cost));
}
};
for &u in cands.iter().take(16) {
if Instant::now() >= deadline {
return out;
}
let mu = state.my_units[u];
let ou_now = state.other_units[u];
let ou_pred = opp_after_units[u];
let targets = [ou_now, ou_pred];
let t_len = if ou_pred == ou_now { 1 } else { 2 };
for &ou in &targets[..t_len] {
if ou >= mu {
let cost = (ou - mu + 1) as usize;
if (2..=5).contains(&cost) && (cost as u8) <= cap[u] {
push_atom(u, cost);
let prefix = vec![u; cost];
if let Some(act) = greedy_complete_with_prep(
graph,
state,
prepared.as_ref(),
&prefix,
cands,
cap,
None,
opp_act,
turn,
max_turns,
tol_model,
) {
out.push(act);
}
}
}
}
}
if turns_left >= 2 {
for &u in cands.iter().take(14) {
if Instant::now() >= deadline {
return out;
}
if graph.deg[u] >= 4 {
let target_u = if REQUIRE_CONTROL_FOR_PROPAGATION {
5i16.max(state.other_units[u] + 1)
} else {
5i16
};
if state.my_units[u] < target_u {
let need = (target_u - state.my_units[u]) as usize;
if (1..=5).contains(&need) && (need as u8) <= cap[u] {
push_atom(u, need);
let prefix = vec![u; need];
if let Some(act) = greedy_complete_with_prep(
graph,
state,
prepared.as_ref(),
&prefix,
cands,
cap,
None,
opp_act,
turn,
max_turns,
tol_model,
) {
out.push(act);
}
}
}
}
}
}
for &u in cands.iter().take(12) {
if Instant::now() >= deadline {
return out;
}
if state.my_units[u] > state.other_units[u]
&& (state.opp_can_assign & (1u128 << u)) != 0
&& state.my_units[u] - state.other_units[u] <= 2
&& cap[u] >= 2
{
push_atom(u, 2);
let prefix = vec![u, u];
if let Some(act) = greedy_complete_with_prep(
graph,
state,
prepared.as_ref(),
&prefix,
cands,
cap,
None,
opp_act,
turn,
max_turns,
tol_model,
) {
out.push(act);
}
}
}
let atom_limit = atoms.len().min(6);
for (i, &(u1, k1)) in atoms.iter().take(atom_limit).enumerate() {
if Instant::now() >= deadline {
break;
}
for &(u2, k2) in atoms.iter().take(atom_limit).skip(i + 1) {
if u1 == u2 || k1 + k2 > 5 {
continue;
}
if Instant::now() >= deadline {
break;
}
let mut prefix = Vec::with_capacity(k1 + k2);
for _ in 0..k1 {
prefix.push(u1);
}
for _ in 0..k2 {
prefix.push(u2);
}
if prefix.len() == 5 {
out.push(Action::new(
[
prefix[0] as u8,
prefix[1] as u8,
prefix[2] as u8,
prefix[3] as u8,
prefix[4] as u8,
],
None,
));
} else if let Some(act) = greedy_complete_with_prep(
graph,
state,
prepared.as_ref(),
&prefix,
cands,
cap,
None,
opp_act,
turn,
max_turns,
tol_model,
) {
out.push(act);
}
}
}
let (my_total, _) = state.total_units();
if my_total <= 6 && Instant::now() < deadline {
let mut best_safe = None;
let mut best_val = -1e9f32;
for &u in cands {
let mask = graph.adj_mask[u];
let my_nbr = (mask & my_ctrl).count_ones() as i32;
let opp_nbr = (mask & opp_ctrl).count_ones() as i32;
let val = ((my_nbr - opp_nbr) as f32) * 20.0 + (state.my_units[u] as f32) * 5.0
- (state.other_units[u] as f32) * 10.0;
if val > best_val && cap[u] >= 3 {
best_val = val;
best_safe = Some(u);
}
}
if let Some(u) = best_safe {
let cnt = (cap[u] as usize).min(5);
let prefix = vec![u; cnt];
if let Some(act) = greedy_complete_with_prep(
graph,
state,
prepared.as_ref(),
&prefix,
cands,
cap,
None,
opp_act,
turn,
max_turns,
tol_model,
) {
out.push(act);
}
}
}
let mut wide = Vec::with_capacity(5);
for &u in cands {
if cap[u] >= 1
&& state.my_units[u] <= state.other_units[u]
&& state.other_units[u] - state.my_units[u] <= 1
{
wide.push(u);
if wide.len() == 5 {
break;
}
}
}
if wide.len() == 5 {
out.push(Action::new(
[
wide[0] as u8,
wide[1] as u8,
wide[2] as u8,
wide[3] as u8,
wide[4] as u8,
],
None,
));
}
out
}
fn predict_opponent_actions(
graph: &Graph,
state: &State,
turn: usize,
max_turns: usize,
tol_model: TolModel,
cfg: &SearchConfig,
deadline: Instant,
) -> Vec<(f32, Action)> {
let opp_state = state.flipped();
let passive = Action::passive();
if opp_state.can_assign == 0 {
let opp_props = eligible_propagations(graph, &opp_state, &opp_state.my_units);
if let Some(&best_p) = opp_props.first() {
let prop_only = Action {
placements: [255; 5],
prop: Some(best_p as u8),
};
return vec![(0.75, prop_only), (0.25, passive)];
}
return vec![(1.0, passive)];
}
let opp_legal = legal_planets(&opp_state);
if opp_legal.is_empty() {
return vec![(1.0, passive)];
}
let opp_cap = per_planet_cap(&opp_state, &opp_legal, tol_model);
let opp_cands = select_top_candidates(
graph,
&opp_state,
&opp_legal,
&opp_cap,
turn,
max_turns,
cfg.opp_cands,
);
let mut raw_actions: Vec<(f32, Action)> = Vec::new();
for win_act in find_immediate_wins(graph, &opp_state, &opp_legal, &opp_cap, tol_model)
.into_iter()
.take(2)
{
let sim = simulate_turn(graph, &opp_state, &win_act, &passive, tol_model);
let sc = evaluate_state(graph, &sim, turn + 1, max_turns);
raw_actions.push((sc, win_act));
}
let beam_res = beam_search_placements(
graph,
&opp_state,
&opp_cands,
&opp_cap,
None,
&passive,
turn,
max_turns,
tol_model,
cfg.opp_beam_width,
deadline,
);
for &(sc, act) in beam_res.iter().take(4) {
raw_actions.push((sc, act));
}
let opp_props = eligible_propagations(graph, &opp_state, &opp_state.my_units);
if let Some(&best_p) = opp_props.first() {
if graph.deg[best_p] >= 3 && Instant::now() < deadline {
let prop_res = beam_search_placements(
graph,
&opp_state,
&opp_cands,
&opp_cap,
Some(best_p as u8),
&passive,
turn,
max_turns,
tol_model,
cfg.opp_prop_width,
deadline,
);
if let Some(&(sc, act)) = prop_res.first() {
raw_actions.push((sc, act));
}
}
}
if Instant::now() < deadline {
let mut attack_targets: Vec<usize> = opp_cands
.iter()
.copied()
.filter(|&u| {
state.my_units[u] > state.other_units[u]
&& state.my_units[u] - state.other_units[u] <= 4
})
.collect();
attack_targets
.sort_by_key(|&u| (state.my_units[u] - state.other_units[u], -(graph.deg[u] as i16)));
if let Some(&target) = attack_targets.first() {
let cost = (state.my_units[target] - state.other_units[target] + 1) as usize;
if cost <= 5 && (cost as u8) <= opp_cap[target] {
let prefix = vec![target; cost];
if let Some(act) = greedy_complete(
graph,
&opp_state,
&prefix,
&opp_cands,
&opp_cap,
None,
&passive,
turn,
max_turns,
tol_model,
) {
let sim = simulate_turn(graph, &opp_state, &act, &passive, tol_model);
let sc = evaluate_state(graph, &sim, turn + 1, max_turns);
raw_actions.push((sc, act));
}
}
}
}
raw_actions.sort_by(|a, b| cmp_f32_desc(a.0, b.0));
let mut seen = HashSet::new();
let mut top = Vec::new();
for (_, act) in raw_actions {
if seen.insert(act) {
top.push(act);
if top.len() >= 4 {
break;
}
}
}
if top.is_empty() {
return vec![(1.0, passive)];
}
let base_weights = [0.42f32, 0.25, 0.16, 0.09];
let mut weighted = Vec::with_capacity(top.len() + 1);
let mut w_sum = 0.0f32;
for (i, act) in top.into_iter().enumerate() {
let w = base_weights[i];
weighted.push((w, act));
w_sum += w;
}
let passive_w = 0.08f32;
weighted.push((passive_w, passive));
w_sum += passive_w;
for item in &mut weighted {
item.0 /= w_sum;
}
weighted
}
fn fast_greedy_action(
graph: &Graph,
state: &State,
turn: usize,
max_turns: usize,
tol_model: TolModel,
max_cands: usize,
) -> Action {
let passive = Action::passive();
if state.can_assign == 0 {
let props = eligible_propagations(graph, state, &state.my_units);
if let Some(&p) = props.first() {
if graph.deg[p] >= 4
&& (graph.deg[p] >= 5 || count_useful_prop_neighbors(graph, state, p, true) >= 2)
{
let prop_only = Action {
placements: [255; 5],
prop: Some(p as u8),
};
let s_prop = simulate_turn(graph, state, &prop_only, &passive, tol_model);
let s_pass = simulate_turn(graph, state, &passive, &passive, tol_model);
if evaluate_state(graph, &s_prop, turn + 1, max_turns)
> evaluate_state(graph, &s_pass, turn + 1, max_turns)
{
return prop_only;
}
}
}
return passive;
}
let legal = legal_planets(state);
if legal.is_empty() {
return passive;
}
let cap = per_planet_cap(state, &legal, tol_model);
let cands = select_top_candidates(graph, state, &legal, &cap, turn, max_turns, max_cands);
let fallback = Action::new([cands[0] as u8; 5], None);
let prep_no_prop = if !ALLOW_SAME_TURN_PROPAGATION {
Some(PreparedTurn::new(graph, state, None, &passive, tol_model))
} else {
None
};
let mut best_no_prop = greedy_complete_with_prep(
graph,
state,
prep_no_prop.as_ref(),
&[],
&cands,
&cap,
None,
&passive,
turn,
max_turns,
tol_model,
)
.unwrap_or(fallback);
if turn + 1 >= max_turns {
let eval_no_prop = |act: &Action| {
if let Some(ref p0) = prep_no_prop {
p0.eval_placements(graph, &act.placements, None, turn + 1, max_turns)
} else {
let s = simulate_turn(graph, state, act, &passive, tol_model);
evaluate_state(graph, &s, turn + 1, max_turns)
}
};
let mut best_sc = eval_no_prop(&best_no_prop);
let mut flips: Vec<(usize, usize)> = cands
.iter()
.filter_map(|&u| {
let mu = state.my_units[u];
let ou = state.other_units[u];
if ou >= mu {
let cost = (ou - mu + 1) as usize;
if (2..=5).contains(&cost) && (cost as u8) <= cap[u] {
return Some((cost, u));
}
}
None
})
.collect();
flips.sort_by_key(|&(cost, _)| cost);
for &(cost, u) in flips.iter().take(3) {
let prefix = vec![u; cost];
if let Some(act) = greedy_complete_with_prep(
graph,
state,
prep_no_prop.as_ref(),
&prefix,
&cands,
&cap,
None,
&passive,
turn,
max_turns,
tol_model,
) {
let sc = eval_no_prop(&act);
if sc > best_sc {
best_sc = sc;
best_no_prop = act;
}
}
}
}
let props = eligible_propagations(graph, state, &state.my_units);
if let Some(&p) = props.first() {
if graph.deg[p] >= 4
&& (graph.deg[p] >= 5 || count_useful_prop_neighbors(graph, state, p, true) >= 2)
{
let prep_prop = if !ALLOW_SAME_TURN_PROPAGATION {
Some(PreparedTurn::new(
graph,
state,
Some(p as u8),
&passive,
tol_model,
))
} else {
None
};
if let Some(prop_act) = greedy_complete_with_prep(
graph,
state,
prep_prop.as_ref(),
&[],
&cands,
&cap,
Some(p as u8),
&passive,
turn,
max_turns,
tol_model,
) {
let (sc0, sc1) = if let (Some(ref p0), Some(ref p1)) = (&prep_no_prop, &prep_prop)
{
(
p0.eval_placements(graph, &best_no_prop.placements, None, turn + 1, max_turns),
p1.eval_placements(graph, &prop_act.placements, None, turn + 1, max_turns),
)
} else {
let s0 = simulate_turn(graph, state, &best_no_prop, &passive, tol_model);
let s1 = simulate_turn(graph, state, &prop_act, &passive, tol_model);
(
evaluate_state(graph, &s0, turn + 1, max_turns),
evaluate_state(graph, &s1, turn + 1, max_turns),
)
};
if sc1 > sc0 {
return prop_act;
}
}
}
}
best_no_prop
}
#[allow(clippy::too_many_arguments)]
fn score_against_ensemble(
graph: &Graph,
state: &State,
my_act: &Action,
opp_ensemble: &[(f32, Action)],
prepared_ensemble: Option<&[(f32, PreparedTurn)]>,
turn: usize,
max_turns: usize,
tol_model: TolModel,
) -> f32 {
let mut min_val = f32::INFINITY;
let mut exp_val = 0.0f32;
if let Some(preps) = prepared_ensemble {
let my_pl = if my_act.is_passive() {
&my_act.placements[..0]
} else {
&my_act.placements[..5]
};
for (w, prep) in preps {
let v = prep.eval_placements(graph, my_pl, my_act.prop, turn + 1, max_turns);
if v < min_val {
min_val = v;
}
exp_val += *w * v;
}
} else {
for (w, opp_act) in opp_ensemble {
let next = simulate_turn(graph, state, my_act, opp_act, tol_model);
let v = evaluate_state(graph, &next, turn + 1, max_turns);
if v < min_val {
min_val = v;
}
exp_val += *w * v;
}
}
0.45 * min_val + 0.55 * exp_val
}
fn choose_action(
graph: &Graph,
state: &State,
turn: usize,
max_turns: usize,
tol_model: TolModel,
turn_start: Instant,
) -> Action {
let cfg = SearchConfig::for_map(graph.n, turn);
let total_budget_ms = if turn == 0 {
TURN0_BUDGET_MS
} else {
TURN_SOFT_BUDGET_MS
};
let hard_budget_ms = if turn == 0 {
TURN0_BUDGET_MS + 40
} else {
TURN_HARD_BUDGET_MS
};
let soft_deadline = turn_start + Duration::from_millis(total_budget_ms);
let hard_deadline = turn_start + Duration::from_millis(hard_budget_ms);
let legal = legal_planets(state);
let cap = per_planet_cap(state, &legal, tol_model);
let immediate_wins = find_immediate_wins(graph, state, &legal, &cap, tol_model);
let opp_deadline = turn_start + Duration::from_millis((total_budget_ms / 5).max(4));
let opp_ensemble =
predict_opponent_actions(graph, state, turn, max_turns, tol_model, &cfg, opp_deadline);
let opp_primary = opp_ensemble[0].1;
if !immediate_wins.is_empty() {
let mut opp_props: Vec<usize> = Vec::new();
for u in 0..state.n {
if can_propagate_units(state.other_units[u], state.my_units[u]) && graph.deg[u] >= 1 {
opp_props.push(u);
}
}
for &win_act in &immediate_wins {
let mut guaranteed = true;
for (_, opp_act) in &opp_ensemble {
let after = simulate_turn(graph, state, &win_act, opp_act, tol_model);
let (mc, _) = after.control_masks();
if mc.count_ones() as usize != state.n {
guaranteed = false;
break;
}
}
if guaranteed && (state.opp_can_assign != 0 || !opp_props.is_empty()) {
let after_passive =
simulate_turn(graph, state, &win_act, &Action::passive(), tol_model);
let mut prop_tests: Vec<Option<u8>> = Vec::with_capacity(opp_props.len() + 1);
if state.opp_can_assign != 0 {
prop_tests.push(None);
}
for &op in &opp_props {
prop_tests.push(Some(op as u8));
}
for opp_prop in prop_tests {
let opp_def = if state.opp_can_assign != 0 {
let prop_adj = opp_prop.map_or(0u128, |op| graph.adj_mask[op as usize]);
let mut weakest_u = None;
let mut weakest_margin = i16::MAX;
let mut mask = state.opp_can_assign;
while mask != 0 {
let u = mask.trailing_zeros() as usize;
mask &= mask - 1;
if u < state.n {
let bonus = if (prop_adj & (1u128 << u)) != 0 { 1 } else { 0 };
let m = after_passive.my_units[u]
- after_passive.other_units[u]
- bonus;
if m < weakest_margin {
weakest_margin = m;
weakest_u = Some(u);
}
}
}
match weakest_u {
Some(wu) => Action::new([wu as u8; 5], opp_prop),
None => Action {
placements: [255; 5],
prop: opp_prop,
},
}
} else {
Action {
placements: [255; 5],
prop: opp_prop,
}
};
let after = simulate_turn(graph, state, &win_act, &opp_def, tol_model);
let (mc, _) = after.control_masks();
if mc.count_ones() as usize != state.n {
guaranteed = false;
break;
}
}
}
if guaranteed {
return sanitize_action(graph, state, win_act, &legal, &cap);
}
}
}
let cands = select_top_candidates(graph, state, &legal, &cap, turn, max_turns, cfg.main_cands);
let aux_cands = &cands[..cands.len().min(cfg.aux_cands)];
let main_deadline = turn_start + Duration::from_millis((total_budget_ms * 44) / 100);
let prop_deadline = turn_start + Duration::from_millis((total_budget_ms * 58) / 100);
let bundle_deadline = turn_start + Duration::from_millis((total_budget_ms * 68) / 100);
let passive_deadline = turn_start + Duration::from_millis((total_budget_ms * 75) / 100);
let mut candidate_pool: Vec<Action> = Vec::with_capacity(144);
for &win_act in &immediate_wins {
candidate_pool.push(win_act);
}
let turns_left = max_turns.saturating_sub(turn);
let main_beam = beam_search_placements(
graph,
state,
&cands,
&cap,
None,
&opp_primary,
turn,
max_turns,
tol_model,
cfg.main_beam_width,
main_deadline,
);
for &(_, act) in main_beam.iter().take(24) {
candidate_pool.push(act);
}
let props = eligible_propagations(graph, state, &state.my_units);
for &p in props.iter().take(4) {
for &(_, base_act) in main_beam.iter().take(6) {
candidate_pool.push(Action::new(base_act.placements, Some(p as u8)));
}
}
let mut prop_beams_run = 0usize;
for (idx, &p) in props.iter().enumerate() {
if prop_beams_run >= cfg.max_prop_beams || Instant::now() >= prop_deadline {
break;
}
let useful = count_useful_prop_neighbors(graph, state, p, true);
let worth_beam = graph.deg[p] >= 4 || useful >= 2 || (idx == 0 && graph.deg[p] >= 3);
if !worth_beam {
continue;
}
prop_beams_run += 1;
let prop_beam = beam_search_placements(
graph,
state,
aux_cands,
&cap,
Some(p as u8),
&opp_primary,
turn,
max_turns,
tol_model,
cfg.prop_beam_width,
prop_deadline,
);
for &(_, act) in prop_beam.iter().take(6) {
candidate_pool.push(act);
}
if turns_left >= 2 && (state.can_assign & (1u128 << p)) != 0 && Instant::now() < prop_deadline {
let after_prop = state.my_units[p] - 5;
let target_u = if REQUIRE_CONTROL_FOR_PROPAGATION {
5i16.max(state.other_units[p] + 1)
} else {
5i16
};
let refill = (target_u - after_prop).max(0) as usize;
if (1..=5).contains(&refill) && (refill as u8) <= cap[p] {
let prefix = vec![p; refill];
if let Some(act) = greedy_complete(
graph,
state,
&prefix,
aux_cands,
&cap,
Some(p as u8),
&opp_primary,
turn,
max_turns,
tol_model,
) {
candidate_pool.push(act);
}
}
}
}
if Instant::now() < bundle_deadline {
let bundles = generate_bundle_actions(
graph,
state,
aux_cands,
&cap,
&opp_primary,
turn,
max_turns,
tol_model,
bundle_deadline,
);
candidate_pool.extend(bundles);
}
if Instant::now() < passive_deadline {
let passive_beam = beam_search_placements(
graph,
state,
aux_cands,
&cap,
None,
&Action::passive(),
turn,
max_turns,
tol_model,
cfg.passive_beam_width,
passive_deadline,
);
for &(_, act) in passive_beam.iter().take(10) {
candidate_pool.push(act);
}
}
let mut seen = HashSet::with_capacity(candidate_pool.len() * 2);
candidate_pool.retain(|a| seen.insert(*a));
if candidate_pool.is_empty() {
let fb = legal[0] as u8;
return sanitize_action(graph, state, Action::new([fb; 5], None), &legal, &cap);
}
let prepared_ensemble: Option<Vec<(f32, PreparedTurn)>> = if !ALLOW_SAME_TURN_PROPAGATION {
Some(
opp_ensemble
.iter()
.map(|&(w, ref opp_act)| (w, PreparedTurn::new(graph, state, None, opp_act, tol_model)))
.collect(),
)
} else {
None
};
let mut scored: Vec<(f32, Action)> = Vec::with_capacity(candidate_pool.len() + 8);
for act in candidate_pool {
if Instant::now() >= hard_deadline && !scored.is_empty() {
break;
}
let sc = score_against_ensemble(
graph,
state,
&act,
&opp_ensemble,
prepared_ensemble.as_deref(),
turn,
max_turns,
tol_model,
);
scored.push((sc, act));
}
scored.sort_by(|a, b| cmp_f32_desc(a.0, b.0));
let polish_deadline = if turns_left >= 2 {
turn_start + Duration::from_millis((total_budget_ms * 82) / 100)
} else {
soft_deadline
};
let mut best_score = scored[0].0;
let mut best_act = scored[0].1;
let polish_cands = &cands[..cands.len().min(cfg.polish_cands)];
let mut pair_targets: Vec<usize> = Vec::with_capacity(8);
for &u in polish_cands {
if cap[u] >= 2 {
let mu = state.my_units[u];
let ou = state.other_units[u];
let is_flip = ou >= mu && (ou - mu + 1) <= 3;
let is_def = mu > ou && (state.opp_can_assign & (1u128 << u)) != 0 && mu - ou <= 2;
let is_hub = turns_left >= 2 && graph.deg[u] >= 4 && mu < 5;
if is_flip || is_def || is_hub {
pair_targets.push(u);
if pair_targets.len() >= 8 {
break;
}
}
}
}
let mut improved = true;
while improved && Instant::now() < polish_deadline {
improved = false;
for slot in 0..5 {
if Instant::now() >= polish_deadline {
break;
}
if slot > 0 && best_act.placements[slot] == best_act.placements[slot - 1] {
continue;
}
let mut counts = [0u8; MAX_N];
for (k, &p) in best_act.placements.iter().enumerate() {
if k != slot {
counts[p as usize] += 1;
}
}
for &u in polish_cands {
if u as u8 == best_act.placements[slot] || counts[u] >= cap[u] {
continue;
}
let mut next_pl = best_act.placements;
next_pl[slot] = u as u8;
let cand_act = Action::new(next_pl, best_act.prop);
let sc = score_against_ensemble(
graph,
state,
&cand_act,
&opp_ensemble,
prepared_ensemble.as_deref(),
turn,
max_turns,
tol_model,
);
if sc > best_score + 1e-3 {
best_score = sc;
best_act = cand_act;
improved = true;
break;
}
}
if improved {
break;
}
}
if !improved && !pair_targets.is_empty() && Instant::now() < polish_deadline {
'pair_outer: for s1 in 0..5 {
if s1 > 0 && best_act.placements[s1] == best_act.placements[s1 - 1] {
continue;
}
for s2 in (s1 + 1)..5 {
if s2 > s1 + 1 && best_act.placements[s2] == best_act.placements[s2 - 1] {
continue;
}
if Instant::now() >= polish_deadline {
break 'pair_outer;
}
let mut counts = [0u8; MAX_N];
for (k, &p) in best_act.placements.iter().enumerate() {
if k != s1 && k != s2 {
counts[p as usize] += 1;
}
}
for &u in &pair_targets {
if counts[u] + 2 > cap[u] {
continue;
}
if best_act.placements[s1] == u as u8 && best_act.placements[s2] == u as u8
{
continue;
}
let mut next_pl = best_act.placements;
next_pl[s1] = u as u8;
next_pl[s2] = u as u8;
let cand_act = Action::new(next_pl, best_act.prop);
let sc = score_against_ensemble(
graph,
state,
&cand_act,
&opp_ensemble,
prepared_ensemble.as_deref(),
turn,
max_turns,
tol_model,
);
if sc > best_score + 1e-3 {
best_score = sc;
best_act = cand_act;
improved = true;
break 'pair_outer;
}
}
}
}
}
if !improved && Instant::now() < polish_deadline {
let mut prop_tries: Vec<Option<u8>> = vec![None];
for &p in props.iter().take(4) {
prop_tries.push(Some(p as u8));
}
for pt in prop_tries {
if pt == best_act.prop {
continue;
}
let cand_act = Action::new(best_act.placements, pt);
let sc = score_against_ensemble(
graph,
state,
&cand_act,
&opp_ensemble,
prepared_ensemble.as_deref(),
turn,
max_turns,
tol_model,
);
if sc > best_score + 1e-3 {
best_score = sc;
best_act = cand_act;
improved = true;
break;
}
}
}
}
if best_act != scored[0].1 {
scored.push((best_score, best_act));
scored.sort_by(|a, b| cmp_f32_desc(a.0, b.0));
let mut dedup = HashSet::with_capacity(scored.len() * 2);
scored.retain(|item| dedup.insert(item.1));
}
if turns_left >= 2 && Instant::now() < soft_deadline {
let mut rerank_pool: Vec<(f32, Action)> = Vec::with_capacity(cfg.rerank_limit);
for &item in scored.iter().take(cfg.rerank_base) {
rerank_pool.push(item);
}
for &(sc1, act) in scored.iter().skip(cfg.rerank_base).take(24) {
if rerank_pool.len() >= cfg.rerank_limit {
break;
}
let charges_hub = act.placements.iter().any(|&p| {
let u = p as usize;
graph.deg[u] >= 4 && state.my_units[u] < 5
});
let distinct_prop = act.prop != scored[0].1.prop;
if charges_hub || distinct_prop {
rerank_pool.push((sc1, act));
}
}
let opp_look = opp_ensemble.len().min(2);
let w2_blend = if turns_left == 2 { 0.50 } else { 0.12 };
let w1_blend = 1.0 - w2_blend;
let mut reranked: Vec<(f32, Action)> = Vec::with_capacity(rerank_pool.len());
for &(sc1, act) in &rerank_pool {
if Instant::now() >= soft_deadline {
break;
}
let mut sc2_sum = 0.0f32;
let mut w_sum = 0.0f32;
let mut min_v2 = f32::INFINITY;
let mut aborted = false;
for (w, opp_act) in opp_ensemble.iter().take(opp_look) {
if Instant::now() >= hard_deadline {
aborted = true;
break;
}
let s1 = simulate_turn(graph, state, &act, opp_act, tol_model);
let (mc1, oc1) = s1.control_masks();
let (mu1, ou1) = s1.total_units();
let v2 = if mc1.count_ones() as usize == state.n
|| oc1.count_ones() as usize == state.n
|| mu1 == 0
|| ou1 == 0
{
evaluate_state(graph, &s1, turn + 1, max_turns)
} else {
let my2 = fast_greedy_action(
graph,
&s1,
turn + 1,
max_turns,
tol_model,
cfg.fast_greedy_cands,
);
let opp_s1 = s1.flipped();
let opp2 = fast_greedy_action(
graph,
&opp_s1,
turn + 1,
max_turns,
tol_model,
cfg.fast_greedy_cands,
);
let s2 = simulate_turn(graph, &s1, &my2, &opp2, tol_model);
evaluate_state(graph, &s2, turn + 2, max_turns)
};
if v2 < min_v2 {
min_v2 = v2;
}
sc2_sum += *w * v2;
w_sum += *w;
}
if aborted {
break;
}
let sc2 = if w_sum > 0.0 {
0.40 * min_v2 + 0.60 * (sc2_sum / w_sum)
} else {
sc1
};
let blended = w1_blend * sc1 + w2_blend * sc2;
reranked.push((blended, act));
}
if reranked.len() >= 2 {
reranked.sort_by(|a, b| cmp_f32_desc(a.0, b.0));
best_act = reranked[0].1;
}
}
sanitize_action(graph, state, best_act, &legal, &cap)
}
fn sanitize_action(
graph: &Graph,
state: &State,
mut act: Action,
legal: &[usize],
cap: &[u8; MAX_N],
) -> Action {
let n = state.n;
let fallback = legal.first().copied().unwrap_or(0) as u8;
let mut counts = [0u8; MAX_N];
for p in &mut act.placements {
let u = *p as usize;
let in_bounds = u < n;
let can_ok = in_bounds && (state.can_assign == 0 || (state.can_assign & (1u128 << u)) != 0);
let cap_ok = in_bounds && counts[u] < cap[u];
if can_ok && cap_ok {
counts[u] += 1;
} else {
let mut replacement = None;
for &v in legal {
if v < n
&& (state.can_assign == 0 || (state.can_assign & (1u128 << v)) != 0)
&& counts[v] < cap[v]
{
replacement = Some(v as u8);
break;
}
}
let chosen = replacement.unwrap_or(fallback);
*p = chosen;
if (chosen as usize) < n {
counts[chosen as usize] += 1;
}
}
}
if let Some(p) = act.prop {
let u = p as usize;
let pre_ok = u < n && graph.deg[u] >= 1 && {
if ALLOW_SAME_TURN_PROPAGATION {
let mut post_u = state.my_units[u];
for &pl in &act.placements {
if pl as usize == u {
post_u += 1;
}
}
can_propagate_units(post_u, state.other_units[u])
} else {
can_propagate_units(state.my_units[u], state.other_units[u])
}
};
if !pre_ok {
act.prop = None;
} else {
let after = simulate_turn(graph, state, &act, &Action::passive(), TolModel::default());
let (my_total, _) = after.total_units();
if my_total == 0 {
act.prop = None;
}
}
}
act
}
fn update_tol_model(
tol_model: &mut TolModel,
prev_state: &State,
prev_act: &Action,
curr_state: &State,
) {
let mut placed = [0i8; MAX_N];
for &p in &prev_act.placements {
let u = p as usize;
if u < prev_state.n {
placed[u] += 1;
}
}
for u in 0..prev_state.n {
let prev_t = prev_state.my_tol[u];
let curr_t = curr_state.my_tol[u];
if placed[u] >= 2 {
let delta = prev_t - curr_t;
if delta >= 2 {
tol_model.per_unit = true;
tol_model.observed_decay = true;
} else if delta == 1 && prev_t >= 2 {
tol_model.per_unit = false;
tol_model.observed_decay = true;
}
} else if placed[u] == 0 && prev_t < 5 && curr_t > prev_t {
tol_model.regen = tol_model.regen.max(curr_t - prev_t);
}
let opp_prev_t = prev_state.other_tol[u];
let opp_curr_t = curr_state.other_tol[u];
let opp_delta_t = opp_prev_t - opp_curr_t;
if opp_delta_t >= 2 {
tol_model.per_unit = true;
tol_model.observed_decay = true;
} else if opp_delta_t == 1 && opp_prev_t >= 2 {
let opp_unit_gain = curr_state.other_units[u] - prev_state.other_units[u];
if opp_unit_gain >= 3 {
tol_model.per_unit = false;
tol_model.observed_decay = true;
}
} else if opp_prev_t < 5 && opp_curr_t > opp_prev_t {
tol_model.regen = tol_model.regen.max(opp_curr_t - opp_prev_t);
}
}
}
fn read_next_line<R: BufRead>(reader: &mut R, buf: &mut String) -> Option<bool> {
buf.clear();
match reader.read_line(buf) {
Ok(0) => Some(false), // EOF
Ok(_) => Some(true),
Err(_) => None,
}
}
fn main() {
let stdin = io::stdin();
let mut reader = stdin.lock();
let stdout = io::stdout();
let mut writer = BufWriter::new(stdout.lock());
let mut line = String::new();
if !matches!(read_next_line(&mut reader, &mut line), Some(true)) {
return;
}
let mut first = line.split_whitespace();
let planet_count: usize = first.next().and_then(|s| s.parse().ok()).unwrap_or(0);
let edge_count: usize = first.next().and_then(|s| s.parse().ok()).unwrap_or(0);
if planet_count == 0 || planet_count > MAX_N {
return;
}
let mut edges = Vec::with_capacity(edge_count);
for _ in 0..edge_count {
if !matches!(read_next_line(&mut reader, &mut line), Some(true)) {
return;
}
let mut it = line.split_whitespace();
if let (Some(a), Some(b)) = (
it.next().and_then(|s| s.parse::<usize>().ok()),
it.next().and_then(|s| s.parse::<usize>().ok()),
) {
edges.push((a, b));
}
}
let mut graph = Graph::new(planet_count, &edges);
let max_turns = planet_count;
let mut turn = 0usize;
let mut tol_model = TolModel::default();
let mut prev_state: Option<State> = None;
let mut prev_act: Option<Action> = None;
loop {
let mut my_units = [0i16; MAX_N];
let mut my_tol = [0i8; MAX_N];
let mut other_units = [0i16; MAX_N];
let mut other_tol = [0i8; MAX_N];
let mut can_assign = 0u128;
for u in 0..planet_count {
if !matches!(read_next_line(&mut reader, &mut line), Some(true)) {
return;
}
let mut it = line.split_whitespace();
my_units[u] = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
my_tol[u] = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
other_units[u] = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
other_tol[u] = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
let ca: i32 = it.next().and_then(|s| s.parse().ok()).unwrap_or(0);
if ca != 0 {
can_assign |= 1u128 << u;
}
}
let turn_start = Instant::now();
let state = State::from_turn_input(
&graph,
my_units,
my_tol,
other_units,
other_tol,
can_assign,
);
if turn == 0 {
graph.init_starts_from_state(&state);
} else if let (Some(ps), Some(pa)) = (&prev_state, &prev_act) {
update_tol_model(&mut tol_model, ps, pa, &state);
}
let act = choose_action(&graph, &state, turn, max_turns, tol_model, turn_start);
for &p in &act.placements {
let _ = writeln!(writer, "{}", p);
}
match act.prop {
Some(p) => {
let _ = writeln!(writer, "{}", p);
}
None => {
let _ = writeln!(writer, "NONE");
}
}
let _ = writer.flush();
prev_state = Some(state);
prev_act = Some(act);
turn += 1;
}
}
