#![forbid(unsafe_code)]
use std::f64::consts::PI; pub const DEFAULT_SEED: &str = "#6750A4";
pub fn sanitize_degrees(x: f64) -> f64 { let r = x.rem_euclid(360.0); if r == 360.0 { 0.0 } else { r } }
fn signum(x: f64) -> f64 { if x < 0.0 { -1.0 } else if x == 0.0 { 0.0 } else { 1.0 } }
pub fn linearized(c: f64) -> f64 { let n = c / 255.0;
if n <= 0.040449936 { n / 12.92 * 100.0 } else { ((n + 0.055) / 1.055).powf(2.4) * 100.0 } }
pub fn delinearized(c: f64) -> f64 { let n = c / 100.0;
let d = if n <= 0.0031308 { n * 12.92 } else { 1.055 * n.powf(1.0 / 2.4) - 0.055 };
(d * 255.0).round().clamp(0.0, 255.0) } fn lab_f(t: f64) -> f64 { let e = 216.0 / 24389.0;
let k = 24389.0 / 27.0; if t > e { t.cbrt() } else { (k * t + 16.0) / 116.0 } } fn lab_invf(ft: f64) -> f64 {
let e = 216.0 / 24389.0; let k = 24389.0 / 27.0; let ft3 = ft * ft * ft;
if ft3 > e { ft3 } else { (116.0 * ft - 16.0) / k } }
pub fn y_from_lstar(l: f64) -> f64 { 100.0 * lab_invf((l + 16.0) / 116.0) }
pub fn lstar_from_y(y: f64) -> f64 { lab_f(y / 100.0) * 116.0 - 16.0 }
pub fn lstar_from_argb(argb: u32) -> f64 { let r = ((argb >> 16) & 255) as f64;
let g = ((argb >> 8) & 255) as f64; let b = (argb & 255) as f64;
lstar_from_y(0.2126 * linearized(r) + 0.7152 * linearized(g) + 0.0722 * linearized(b)) }
pub fn argb_from_rgb(r: f64, g: f64, b: f64) -> u32 {
(0xFF00_0000) | (((r.round() as i64).clamp(0, 255) as u32) << 16)
| (((g.round() as i64).clamp(0, 255) as u32) << 8) | ((b.round() as i64).clamp(0, 255) as u32) }
pub fn argb_from_linrgb(l: [f64; 3]) -> u32 {
argb_from_rgb(delinearized(l[0]), delinearized(l[1]), delinearized(l[2])) }
pub fn argb_from_lstar(l: f64) -> u32 { let c = delinearized(y_from_lstar(l)); argb_from_rgb(c, c, c) }
pub fn parse_hex(hex: &str) -> Option<u32> { let s = hex.trim().trim_start_matches('#');
if s.len() != 6 || !s.chars().all(|c| c.is_ascii_hexdigit()) { return None; }
let n = u32::from_str_radix(s, 16).ok()?; Some(0xFF00_0000 | n) } pub fn hex_string(argb: u32) -> String {
format!("#{:06X}", argb & 0x00FF_FFFF) } #[derive(Clone, Copy, Debug)]
pub struct Hct { pub hue: f64, pub chroma: f64, pub tone: f64, pub argb: u32 }
struct Vc { n: f64, aw: f64, nbb: f64, ncb: f64, c: f64, nc: f64, rgb_d: [f64; 3], fl: f64, z: f64 }
fn make_vc() -> Vc { let xyz = [95.047, 100.0, 108.883];
let r_w = xyz[0] * 0.401288 + xyz[1] * 0.650173 + xyz[2] * -0.051461;
let g_w = xyz[0] * -0.250268 + xyz[1] * 1.204414 + xyz[2] * 0.045854;
let b_w = xyz[0] * -0.002079 + xyz[1] * 0.048952 + xyz[2] * 0.953127;
let adapting = (200.0 / PI) * y_from_lstar(50.0) / 100.0; let f = 0.8 + 2.0 / 10.0;
let c = if f >= 0.9 { 0.59 + (0.69 - 0.59) * (f - 0.9) * 10.0 } else { 0.525 + (0.59 - 0.525) * (f - 0.8) * 10.0 };
let d = (f * (1.0 - (1.0 / 3.6) * ((-adapting - 42.0) / 92.0).exp())).clamp(0.0, 1.0); let nc = f;
let rgb_d = [d * (100.0 / r_w) + 1.0 - d, d * (100.0 / g_w) + 1.0 - d, d * (100.0 / b_w) + 1.0 - d];
let k = 1.0 / (5.0 * adapting + 1.0); let k4 = k * k * k * k; let k4_f = 1.0 - k4;
let fl = k4 * adapting + 0.1 * k4_f * k4_f * (5.0 * adapting).cbrt(); let n = y_from_lstar(50.0) / xyz[1];
let z = 1.48 + n.sqrt(); let nbb = 0.725 / n.powf(0.2); let ncb = nbb;
let fa = [fl * rgb_d[0] * r_w / 100.0, fl * rgb_d[1] * g_w / 100.0, fl * rgb_d[2] * b_w / 100.0];
let ra = [400.0 * fa[0].powf(0.42) / (fa[0].powf(0.42) + 27.13), 400.0 * fa[1].powf(0.42) / (fa[1].powf(0.42) + 27.13), 400.0 * fa[2].powf(0.42) / (fa[2].powf(0.42) + 27.13)];
let aw = (2.0 * ra[0] + ra[1] + 0.05 * ra[2]) * nbb; Vc { n, aw, nbb, ncb, c, nc, rgb_d, fl, z } }
fn cam16_from_argb(argb: u32, vc: &Vc) -> (f64, f64) { let red = ((argb >> 16) & 255) as f64;
let green = ((argb >> 8) & 255) as f64; let blue = (argb & 255) as f64;
let r_l = linearized(red); let g_l = linearized(green); let b_l = linearized(blue);
let x = 0.41233895 * r_l + 0.35762064 * g_l + 0.18051042 * b_l;
let y = 0.2126 * r_l + 0.7152 * g_l + 0.0722 * b_l;
let z = 0.01932141 * r_l + 0.11916382 * g_l + 0.95034478 * b_l;
let r_c = 0.401288 * x + 0.650173 * y - 0.051461 * z; let g_c = -0.250268 * x + 1.204414 * y + 0.045854 * z;
let b_c = -0.002079 * x + 0.048952 * y + 0.953127 * z;
let r_d = vc.rgb_d[0] * r_c; let g_d = vc.rgb_d[1] * g_c; let b_d = vc.rgb_d[2] * b_c;
let adapt = |d: f64| { let af = (vc.fl * d.abs() / 100.0).powf(0.42); signum(d) * 400.0 * af / (af + 27.13) };
let r_a = adapt(r_d); let g_a = adapt(g_d); let b_a = adapt(b_d);
let a = (11.0 * r_a - 12.0 * g_a + b_a) / 11.0; let b = (r_a + g_a - 2.0 * b_a) / 9.0;
let u = (20.0 * r_a + 20.0 * g_a + 21.0 * b_a) / 20.0; let p2 = (40.0 * r_a + 20.0 * g_a + b_a) / 20.0;
let hue = sanitize_degrees(b.atan2(a) * 180.0 / PI); let ac = p2 * vc.nbb;
let j = 100.0 * (ac / vc.aw).powf(vc.c * vc.z); let hue_p = if hue < 20.14 { hue + 360.0 } else { hue };
let e_hue = 0.25 * ((hue_p * PI / 180.0 + 2.0).cos() + 3.8); let p1 = 50000.0 / 13.0 * e_hue * vc.nc * vc.ncb;
let t = p1 * (a * a + b * b).sqrt() / (u + 0.305);
let alpha = t.powf(0.9) * (1.64 - 0.29_f64.powf(vc.n)).powf(0.73); let chroma = alpha * (j / 100.0).sqrt();
(hue, chroma) } impl Hct { pub fn from_int(argb: u32) -> Self { let vc = make_vc();
let (hue, chroma) = cam16_from_argb(argb, &vc); Self { hue, chroma, tone: lstar_from_argb(argb), argb } }
pub fn to_int(hue: f64, chroma: f64, tone: f64) -> u32 { solve_to_int(hue, chroma, tone) }
pub fn from_hct(hue: f64, chroma: f64, tone: f64) -> Self { Self::from_int(solve_to_int(hue, chroma, tone)) }
pub fn hex(&self) -> String { hex_string(self.argb) } } #[derive(Clone, Copy, Debug)]
pub struct TonalPalette { pub hue: f64, pub chroma: f64 } impl TonalPalette {
pub fn from_hue_and_chroma(hue: f64, chroma: f64) -> Self { Self { hue: sanitize_degrees(hue), chroma } }
pub fn from_int(argb: u32) -> Self { let h = Hct::from_int(argb); Self { hue: h.hue, chroma: h.chroma } }
pub fn tone(&self, tone: f64) -> u32 { solve_to_int(self.hue, self.chroma, tone) } }
const SCALED: [[f64; 3]; 3] = [ [0.001200833568784504, 0.002389694492170889, 0.0002795742885861124],
[0.0005891086651375999, 0.0029785502573438758, 0.0003270666104008398],
[0.00010146692491640572, 0.0005364214359186694, 0.0032979401770712076], ]; const LINRGB: [[f64; 3]; 3] = [
[1373.2198709594231, -1100.4251190754821, -7.278681089101213],
[-271.815969077903, 559.6580465940733, -32.46047482791194],
[1.9622899599665666, -57.173814538844006, 308.7233197812385], ];
const Y_LIN: [f64; 3] = [0.2126, 0.7152, 0.0722]; const CRITICAL_PLANES: [f64; 255] = [
0.015176349177441876, 0.045529047532325624, 0.07588174588720938, 0.10623444424209313, 0.13658714259697685, 0.16693984095186062, 0.19729253930674434, 0.2276452376616281, 0.2579979360165119,
0.28835063437139563, 0.3188300904430532, 0.350925934958123, 0.3848314933096426, 0.42057480301049466, 0.458183274052838, 0.4976837250274023, 0.5391024159806381, 0.5824650784040898,
0.6277969426914107, 0.6751227633498623, 0.7244668422128921, 0.775853049866786, 0.829304845476233, 0.8848452951698498, 0.942497089126609, 1.0022825574869039, 1.0642236851973577,
1.1283421258858297, 1.1946592148522128, 1.2631959812511864, 1.3339731595349034, 1.407011200216447, 1.4823302800086415, 1.5599503113873272, 1.6398909516233677, 1.7221716113234105,
1.8068114625156377, 1.8938294463134073, 1.9832442801866852, 2.075074464868551, 2.1693382909216234, 2.2660538449872063, 2.36523901573795, 2.4669114995532007, 2.5710888059345764,
2.6777882626779785, 2.7870270208169257, 2.898822059350997, 3.0131901897720907, 3.1301480604002863, 3.2497121605402226, 3.3718988244681087, 3.4967242352587946, 3.624204428461639,
3.754355295633311, 3.887192587735158, 4.022731918402185, 4.160988767090289, 4.301978482107941, 4.445716283538092, 4.592217266055746, 4.741496401646282, 4.893568542229298, 5.048448422192488,
5.20615066083972, 5.3666897647573375, 5.5300801301023865, 5.696336044816294, 5.865471690767354, 6.037501145825082, 6.212438385869475, 6.390297286737924, 6.571091626112461,
6.7548350853498045, 6.941541251256611, 7.131223617812143, 7.323895587840543, 7.5195704746346665, 7.7182615035334345, 7.919981813454504, 8.124744458384042, 8.332562408825165,
8.543448553206703, 8.757415699253682, 8.974476575321063, 9.194643831691977, 9.417930041841839, 9.644347703669503, 9.873909240696694, 10.106627003236781, 10.342513269534024,
10.58158024687427, 10.8238400726681, 11.069304815507364, 11.317986476196008, 11.569896988756009, 11.825048221409341, 12.083451977536606, 12.345119996613247, 12.610063955123938,
12.878295467455942, 13.149826086772048, 13.42466730586372, 13.702830557985108, 13.984327217668513, 14.269168601521828, 14.55736596900856, 14.848930523210871, 15.143873411576273,
15.44220572664832, 15.743938506781891, 16.04908273684337, 16.35764934889634, 16.66964922287304, 16.985093187232053, 17.30399201960269, 17.62635644741625, 17.95219714852476,
18.281524751807332, 18.614349837764564, 18.95068293910138, 19.290534541298456, 19.633915083172692, 19.98083495742689, 20.331304511189067, 20.685334046541502, 21.042933821039977,
21.404114048223256, 21.76888489811322, 22.137256497705877, 22.50923893145328, 22.884842241736916, 23.264076429332462, 23.6469514538663, 24.033477234264016, 24.42366364919083,
24.817520537484558, 25.21505769858089, 25.61628489293138, 26.021211842414342, 26.429848230738664, 26.842203703840827, 27.258287870275353, 27.678110301598522, 28.10168053274597,
28.529008062403893, 28.96010235337422, 29.39497283293396, 29.83362889318845, 30.276079891419332, 30.722335150426627, 31.172403958865512, 31.62629557157785, 32.08401920991837,
32.54558406207592, 33.010999283389665, 33.4802739966603, 33.953417292456834, 34.430438229418264, 34.911345834551085, 35.39614910352207, 35.88485700094671, 36.37747846067349,
36.87402238606382, 37.37449765026789, 37.87891309649659, 38.38727753828926, 38.89959975977785, 39.41588851594697, 39.93615253289054, 40.460400508064545, 40.98864111053629,
41.520882981230194, 42.05713473317016, 42.597404951718396, 43.141702194811224, 43.6900349931913, 44.24241185063697, 44.798841244188324, 45.35933162437017, 45.92389141541209,
46.49252901546552, 47.065252796817916, 47.64207110610409, 48.22299226451468, 48.808024568002054, 49.3971762874833, 49.9904556690408, 50.587870934119984, 51.189430279724725,
51.79514187861014, 52.40501387947288, 53.0190544071392, 53.637271562750364, 54.259673423945976, 54.88626804504493, 55.517063457223934, 56.15206766869424, 56.79128866487574,
57.43473440856916, 58.08241284012621, 58.734331877617365, 59.39049941699807, 60.05092333227251, 60.715611475655585, 61.38457167773311, 62.057811747619894, 62.7353394731159,
63.417162620860914, 64.10328893648692, 64.79372614476921, 65.48848194977529, 66.18756403501224, 66.89098006357258, 67.59873767827808, 68.31084450182222, 69.02730813691093, 69.74813616640164,
70.47333615344107, 71.20291564160104, 71.93688215501312, 72.67524319850172, 73.41800625771542, 74.16517879925733, 74.9167682708136, 75.67278210128072, 76.43322770089146, 77.1981124613393,
77.96744375590167, 78.74122893956174, 79.51947534912904, 80.30219030335869, 81.08938110306934, 81.88105503125999, 82.67721935322541, 83.4778813166706, 84.28304815182372, 85.09272707154808,
85.90692527145302, 86.72564993000343, 87.54890820862819, 88.3767072518277, 89.2090541872801, 90.04595612594655, 90.88742016217518, 91.73345337380438, 92.58406282226491, 93.43925555268066,
94.29903859396902, 95.16341895893969, 96.03240364439274, 96.9059996312159, 97.78421388448044, 98.6670533535366, 99.55452497210776
]; fn sanitize_radians(a: f64) -> f64 { (a + PI * 8.0) % (PI * 2.0) } fn true_delinearized(rgb: f64) -> f64 {
let n = rgb / 100.0; (if n <= 0.0031308 { n * 12.92 } else { 1.055 * n.powf(1.0 / 2.4) - 0.055 }) * 255.0 }
fn chromatic_adaptation(c: f64) -> f64 { let af = c.abs().powf(0.42); signum(c) * 400.0 * af / (af + 27.13) }
fn hue_of(l: [f64; 3]) -> f64 {
let s = [0, 1, 2].map(|i| l[0] * SCALED[i][0] + l[1] * SCALED[i][1] + l[2] * SCALED[i][2]);
let r_a = chromatic_adaptation(s[0]); let g_a = chromatic_adaptation(s[1]);
let b_a = chromatic_adaptation(s[2]); let a = (11.0 * r_a - 12.0 * g_a + b_a) / 11.0;
let b = (r_a + g_a - 2.0 * b_a) / 9.0; b.atan2(a) } fn are_in_cyclic_order(a: f64, b: f64, c: f64) -> bool {
sanitize_radians(b - a) < sanitize_radians(c - a) }
fn lerp_point(s: [f64; 3], t: f64, target: [f64; 3]) -> [f64; 3] {
[s[0] + (target[0] - s[0]) * t, s[1] + (target[1] - s[1]) * t, s[2] + (target[2] - s[2]) * t] }
fn set_coordinate(source: [f64; 3], coord: f64, target: [f64; 3], axis: usize) -> [f64; 3] {
let t = (coord - source[axis]) / (target[axis] - source[axis]); lerp_point(source, t, target) }
fn nth_vertex(y: f64, n: usize) -> [f64; 3] { let coord_a = if n % 4 <= 1 { 0.0 } else { 100.0 };
let coord_b = if n % 2 == 0 { 0.0 } else { 100.0 }; let bounded = |x: f64| x >= 0.0 && x <= 100.0; if n < 4 {
let r = (y - coord_a * Y_LIN[1] - coord_b * Y_LIN[2]) / Y_LIN[0];
if bounded(r) { [r, coord_a, coord_b] } else { [-1.0; 3] } } else if n < 8 {
let g = (y - coord_b * Y_LIN[0] - coord_a * Y_LIN[2]) / Y_LIN[1];
if bounded(g) { [coord_b, g, coord_a] } else { [-1.0; 3] } } else {
let b = (y - coord_a * Y_LIN[0] - coord_b * Y_LIN[1]) / Y_LIN[2];
if bounded(b) { [coord_a, coord_b, b] } else { [-1.0; 3] } } }
fn bisect_to_segment(y: f64, target_hue: f64) -> ([f64; 3], [f64; 3]) { let mut left = [-1.0; 3];
let mut right = [-1.0; 3]; let mut left_hue = 0.0; let mut right_hue = 0.0; let mut initialized = false;
let mut uncut = true; for n in 0..12 { let mid = nth_vertex(y, n); if mid[0] < 0.0 { continue; }
let mid_hue = hue_of(mid); if !initialized {
left = mid; right = mid; left_hue = mid_hue; right_hue = mid_hue; initialized = true; continue; }
if uncut || are_in_cyclic_order(left_hue, mid_hue, right_hue) { uncut = false;
if are_in_cyclic_order(left_hue, target_hue, mid_hue) { right = mid; right_hue = mid_hue; } else {
left = mid; left_hue = mid_hue; } } } (left, right) } fn bisect_to_limit(y: f64, target_hue: f64) -> [f64; 3] {
let (mut left, mut right) = bisect_to_segment(y, target_hue); let mut left_hue = hue_of(left);
for axis in 0..3 { if left[axis] != right[axis] { let (mut l_plane, mut r_plane) = if left[axis] < right[axis] {
((true_delinearized(left[axis]) - 0.5).floor() as i64, (true_delinearized(right[axis]) - 0.5).ceil() as i64)
} else {
((true_delinearized(left[axis]) - 0.5).ceil() as i64, (true_delinearized(right[axis]) - 0.5).floor() as i64) };
for _ in 0..8 { if (r_plane - l_plane).abs() <= 1 { break; } let m_plane = ((l_plane + r_plane) / 2) as usize;
let mid = set_coordinate(left, CRITICAL_PLANES[m_plane.min(254)], right, axis); let mid_hue = hue_of(mid);
if are_in_cyclic_order(left_hue, target_hue, mid_hue) { right = mid; r_plane = m_plane as i64; } else {
left = mid; left_hue = mid_hue; l_plane = m_plane as i64; } } } }
[(left[0] + right[0]) / 2.0, (left[1] + right[1]) / 2.0, (left[2] + right[2]) / 2.0] }
fn inverse_chromatic_adaptation(adapted: f64) -> f64 { let a = adapted.abs();
let base = (27.13 * a / (400.0 - a)).max(0.0); signum(adapted) * base.powf(1.0 / 0.42) }
fn find_result_by_j(hue_rad: f64, chroma: f64, y: f64, vc: &Vc) -> u32 { let mut j = y.sqrt() * 11.0;
let t_inner = 1.0 / (1.64 - 0.29_f64.powf(vc.n)).powf(0.73); let e_hue = 0.25 * ((hue_rad + 2.0).cos() + 3.8);
let p1 = e_hue * (50000.0 / 13.0) * vc.nc * vc.ncb; let h_sin = hue_rad.sin(); let h_cos = hue_rad.cos();
for round in 0..5 { let jn = j / 100.0;
let alpha = if chroma == 0.0 || j == 0.0 { 0.0 } else { chroma / jn.sqrt() };
let t = (alpha * t_inner).powf(1.0 / 0.9); let ac = vc.aw * jn.powf(1.0 / vc.c / vc.z); let p2 = ac / vc.nbb;
let gamma = 23.0 * (p2 + 0.305) * t / (23.0 * p1 + 11.0 * t * h_cos + 108.0 * t * h_sin);
let a = gamma * h_cos; let b = gamma * h_sin; let r_a = (460.0 * p2 + 451.0 * a + 288.0 * b) / 1403.0;
let g_a = (460.0 * p2 - 891.0 * a - 261.0 * b) / 1403.0;
let b_a = (460.0 * p2 - 220.0 * a - 6300.0 * b) / 1403.0; let r_c = inverse_chromatic_adaptation(r_a);
let g_c = inverse_chromatic_adaptation(g_a); let b_c = inverse_chromatic_adaptation(b_a);
let lin = [0, 1, 2].map(|i| r_c * LINRGB[i][0] + g_c * LINRGB[i][1] + b_c * LINRGB[i][2]);
if lin[0] < 0.0 || lin[1] < 0.0 || lin[2] < 0.0 { return 0; }
let fnj = Y_LIN[0] * lin[0] + Y_LIN[1] * lin[1] + Y_LIN[2] * lin[2]; if fnj <= 0.0 { return 0; }
if round == 4 || (fnj - y).abs() < 0.002 {
if lin[0] > 100.01 || lin[1] > 100.01 || lin[2] > 100.01 { return 0; } return argb_from_linrgb(lin); }
j -= (fnj - y) * j / (2.0 * fnj); } 0 } pub fn solve_to_int(hue_degrees: f64, chroma: f64, lstar: f64) -> u32 {
if chroma < 0.0001 || lstar < 0.0001 || lstar > 99.9999 { return argb_from_lstar(lstar); }
let hue_rad = sanitize_degrees(hue_degrees) / 180.0 * PI; let y = y_from_lstar(lstar); let vc = make_vc();
let exact = find_result_by_j(hue_rad, chroma, y, &vc); if exact != 0 { return exact; }
argb_from_linrgb(bisect_to_limit(y, hue_rad)) } #[derive(Clone, Copy, Debug)]
pub struct Surfaces {
    pub bg_base: u32,
    pub bg_deep: u32,
    pub layer1: u32,
    pub layer2: u32,
    pub layer3: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Scheme {
    pub surface: u32,
    pub surface_dim: u32,
    pub surface_bright: u32,
    pub surface_container_lowest: u32,
    pub surface_container_low: u32,
    pub surface_container: u32,
    pub surface_container_high: u32,
    pub surface_container_highest: u32,
    pub primary: u32,
    pub on_primary: u32,
    pub primary_container: u32,
    pub on_primary_container: u32,
    pub secondary: u32,
    pub on_secondary: u32,
    pub secondary_container: u32,
    pub on_secondary_container: u32,
    pub tertiary: u32,
    pub on_tertiary: u32,
    pub tertiary_container: u32,
    pub on_tertiary_container: u32,
    pub error: u32,
    pub on_error: u32,
    pub error_container: u32,
    pub on_error_container: u32,
    pub on_surface: u32,
    pub on_surface_variant: u32,
    pub outline: u32,
    pub outline_variant: u32,
    pub inverse_surface: u32,
    pub inverse_on_surface: u32,
    pub inverse_primary: u32,
}

/// Material 3 Expressive tonal surfaces (neutral palette with balanced chroma 6 and distinct 5-step elevation).
pub fn surfaces(seed_hex: &str, dark: bool) -> Surfaces {
    let seed = parse_hex(seed_hex).unwrap_or_else(|| parse_hex(DEFAULT_SEED).unwrap());
    let hct = Hct::from_int(seed);
    let neutral = TonalPalette::from_hue_and_chroma(hct.hue, 6.0);
    let levels = if dark { [6.0, 11.0, 15.0, 20.0, 26.0] } else { [98.0, 95.0, 91.0, 87.0, 83.0] };
    Surfaces {
        bg_base: neutral.tone(levels[0]),
        bg_deep: neutral.tone(levels[1]),
        layer1: neutral.tone(levels[2]),
        layer2: neutral.tone(levels[3]),
        layer3: neutral.tone(levels[4]),
    }
}

/// Material 3 role map for any HCT seed using the active exCode M3 customization settings
/// (contrast level, chroma scale, and brightness).
pub fn scheme(seed_hex: &str, dark: bool) -> Scheme {
    scheme_with(
        seed_hex,
        dark,
        crate::excode_style::M3SchemeVariant::Expressive,
        crate::excode_style::m3_contrast(),
        crate::excode_style::m3_chroma_scale() as f64,
    )
}

/// Configurable Material 3 Dynamic Color scheme supporting official scheme variants
/// (TonalSpot, Expressive, Vibrant, Neutral, Monochrome, Fidelity), contrast levels
/// (Standard / Medium / High), and user chroma scaling.
pub fn scheme_with(
    seed_hex: &str,
    dark: bool,
    variant: crate::excode_style::M3SchemeVariant,
    contrast: crate::excode_style::M3Contrast,
    chroma_scale: f64,
) -> Scheme {
    use crate::excode_style::M3SchemeVariant;

    let seed = parse_hex(seed_hex).unwrap_or_else(|| parse_hex(DEFAULT_SEED).unwrap());
    let hct = Hct::from_int(seed);
    let cs = chroma_scale.clamp(0.5, 1.6);
    // Pure black / graphite / grey / silver / white seeds (chroma < 4.5) must stay genuinely
    // achromatic instead of snapping to red (hue 0°) with forced chroma!
    let achromatic = hct.chroma < 4.5;
    let is_pure_black = achromatic && hct.tone < 10.0;
    let is_pure_white = achromatic && hct.tone > 92.0;

    let (p_h, p_c, s_h, s_c, t_h, t_c, n_c, nv_c) = if achromatic {
        (hct.hue, 0.0, hct.hue, 0.0, hct.hue, 0.0, 0.0, 0.0)
    } else {
        match variant {
            M3SchemeVariant::TonalSpot => (
                hct.hue, 38.0 * cs,
                hct.hue, 16.0 * cs,
                sanitize_degrees(hct.hue + 60.0), 24.0 * cs,
                6.0 * cs.min(1.2), 8.0 * cs.min(1.2),
            ),
            M3SchemeVariant::Expressive => (
                hct.hue, 44.0 * cs,
                sanitize_degrees(hct.hue + 18.0), 20.0 * cs,
                sanitize_degrees(hct.hue + 120.0), 34.0 * cs,
                8.0 * cs.min(1.25), 11.0 * cs.min(1.25),
            ),
            M3SchemeVariant::Vibrant => (
                hct.hue, (hct.chroma.max(54.0)) * cs,
                sanitize_degrees(hct.hue + 16.0), 26.0 * cs,
                sanitize_degrees(hct.hue + 38.0), 38.0 * cs,
                10.0 * cs.min(1.3), 12.0 * cs.min(1.3),
            ),
            M3SchemeVariant::Neutral => (
                hct.hue, 14.0 * cs,
                hct.hue, 8.0 * cs,
                sanitize_degrees(hct.hue + 30.0), 16.0 * cs,
                2.0, 4.0,
            ),
            M3SchemeVariant::Monochrome => (
                hct.hue, 0.0,
                hct.hue, 0.0,
                hct.hue, 0.0,
                0.0, 0.0,
            ),
            M3SchemeVariant::Fidelity => (
                hct.hue, hct.chroma.clamp(12.0, 84.0) * cs,
                hct.hue, (hct.chroma * 0.42).clamp(8.0, 34.0) * cs,
                sanitize_degrees(hct.hue + 48.0), (hct.chroma * 0.65).clamp(16.0, 52.0) * cs,
                (hct.chroma * 0.12).clamp(4.0, 10.0), (hct.chroma * 0.18).clamp(6.0, 14.0),
            ),
        }
    };

    let primary = TonalPalette::from_hue_and_chroma(p_h, p_c);
    let secondary = TonalPalette::from_hue_and_chroma(s_h, s_c);
    let tertiary = TonalPalette::from_hue_and_chroma(t_h, t_c);
    let neutral = TonalPalette::from_hue_and_chroma(hct.hue, n_c);
    let nv = TonalPalette::from_hue_and_chroma(hct.hue, nv_c);
    let error = TonalPalette::from_hue_and_chroma(25.0, 84.0);

    let cl = contrast.level(); // 0.0, 0.5, 1.0
    // Brightness slider (`m3_brightness`: 0.15..=1.0, neutral at 0.72) shifts surface & accent
    // tones smoothly so dragging Brightness visibly darkens (OLED-deep) or brightens the UI.
    let br = crate::excode_style::m3_brightness() as f64;
    let br_delta = ((br - 0.72) / 0.28).clamp(-1.8, 1.0);
    let oled_shift = if is_pure_black && dark { -5.0 } else if is_pure_white && dark { 2.0 } else { 0.0 };
    let surf_shift = br_delta * 7.5 + oled_shift;
    let accent_shift = br_delta * 10.0 + if is_pure_white && dark { 14.0 } else if is_pure_black && !dark { -24.0 } else { 0.0 };

    let shift = |l: f64, d: f64, dl: f64, dd: f64| -> f64 {
        if dark {
            (d + dd * cl + accent_shift).clamp(0.0, 100.0)
        } else {
            (l + dl * cl + accent_shift * 0.6).clamp(0.0, 100.0)
        }
    };
    let t = |pal: &TonalPalette, l: f64, d: f64| pal.tone(if dark { d } else { l });

    // 5-step M3 tonal surface elevation with clear visual separation + live brightness offset.
    let levels = if dark {
        [
            (6.0 + surf_shift).clamp(1.0, 18.0),
            (10.0 + surf_shift).clamp(3.0, 22.0),
            (14.0 + surf_shift).clamp(6.0, 26.0),
            (19.0 + surf_shift).clamp(10.0, 32.0),
            (24.0 + surf_shift).clamp(14.0, 38.0),
        ]
    } else {
        [
            (98.0 + surf_shift * 0.5).clamp(88.0, 100.0),
            (95.0 + surf_shift * 0.5).clamp(84.0, 99.0),
            (92.0 + surf_shift * 0.5).clamp(80.0, 97.0),
            (88.0 + surf_shift * 0.5).clamp(76.0, 94.0),
            (84.0 + surf_shift * 0.5).clamp(72.0, 91.0),
        ]
    };

    Scheme {
        surface: neutral.tone(levels[0]),
        surface_dim: t(&neutral, 87.0, 6.0),
        surface_bright: t(&neutral, 98.0, 24.0),
        surface_container_lowest: neutral.tone(if dark { (levels[0] - 1.5).max(0.5) } else { 100.0 }),
        surface_container_low: neutral.tone(levels[1]),
        surface_container: neutral.tone(levels[2]),
        surface_container_high: neutral.tone(levels[3]),
        surface_container_highest: neutral.tone(levels[4]),
        primary: primary.tone(shift(40.0, 80.0, -14.0, 10.0)),
        on_primary: primary.tone(shift(100.0, 20.0, 0.0, -12.0)),
        primary_container: primary.tone(shift(90.0, 30.0, -18.0, 12.0)),
        on_primary_container: primary.tone(shift(10.0, 90.0, -8.0, 8.0)),
        secondary: secondary.tone(shift(40.0, 80.0, -14.0, 10.0)),
        on_secondary: secondary.tone(shift(100.0, 20.0, 0.0, -12.0)),
        secondary_container: secondary.tone(shift(90.0, 30.0, -14.0, 10.0)),
        on_secondary_container: secondary.tone(shift(10.0, 90.0, -8.0, 8.0)),
        tertiary: tertiary.tone(shift(40.0, 80.0, -14.0, 10.0)),
        on_tertiary: tertiary.tone(shift(100.0, 20.0, 0.0, -12.0)),
        tertiary_container: tertiary.tone(shift(90.0, 30.0, -14.0, 10.0)),
        on_tertiary_container: tertiary.tone(shift(10.0, 90.0, -8.0, 8.0)),
        error: error.tone(shift(40.0, 80.0, -14.0, 10.0)),
        on_error: error.tone(shift(100.0, 20.0, 0.0, -12.0)),
        error_container: error.tone(shift(90.0, 30.0, -14.0, 10.0)),
        on_error_container: error.tone(shift(10.0, 90.0, -8.0, 8.0)),
        on_surface: neutral.tone(shift(10.0, 92.0, -8.0, 8.0)),
        on_surface_variant: nv.tone(shift(30.0, 80.0, -12.0, 10.0)),
        outline: nv.tone(shift(50.0, 62.0, -14.0, 14.0)),
        outline_variant: nv.tone(shift(80.0, 34.0, -16.0, 14.0)),
        inverse_surface: t(&neutral, 20.0, 90.0),
        inverse_on_surface: t(&neutral, 95.0, 20.0),
        inverse_primary: t(&primary, 80.0, 40.0),
    }
}
