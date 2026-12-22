//! Two-dimensional BlaMka block compression with `fearless_simd` dispatch.

use fearless_simd::{Level, Simd, SimdBase, dispatch, u64x4};

use crate::param::{BLOCK_WORD, Block};

const LO_MASK: u64 = 0xFFFF_FFFF;
const MATRIX_DIM: usize = 8;
const ROW_WORD: usize = 16;

#[inline(always)]
fn simd_level() -> Level {
  #[cfg(feature = "std")]
  {
    Level::new()
  }
  #[cfg(not(feature = "std"))]
  {
    Level::baseline()
  }
}

#[inline(always)]
const fn f_blamka_scalar(a: u64, b: u64) -> u64 {
  let lo = (a & LO_MASK).wrapping_mul(b & LO_MASK);
  a.wrapping_add(b).wrapping_add(lo << 1)
}

#[inline(always)]
const fn g_scalar(a: u64, b: u64, c: u64, d: u64) -> (u64, u64, u64, u64) {
  let a = f_blamka_scalar(a, b);
  let d = (d ^ a).rotate_right(32);
  let c = f_blamka_scalar(c, d);
  let b = (b ^ c).rotate_right(24);
  let a = f_blamka_scalar(a, b);
  let d = (d ^ a).rotate_right(16);
  let c = f_blamka_scalar(c, d);
  let b = (b ^ c).rotate_right(63);
  (a, b, c, d)
}

#[inline]
fn p_round_scalar(v: &mut [u64; ROW_WORD]) {
  for col in 0..4 {
    let (a, b, c, d) = g_scalar(v[col], v[col + 4], v[col + 8], v[col + 12]);
    v[col] = a;
    v[col + 4] = b;
    v[col + 8] = c;
    v[col + 12] = d;
  }

  let (a0, b1, c2, d3) = g_scalar(v[0], v[5], v[10], v[15]);
  v[0] = a0;
  v[5] = b1;
  v[10] = c2;
  v[15] = d3;

  let (a1, b2, c3, d0) = g_scalar(v[1], v[6], v[11], v[12]);
  v[1] = a1;
  v[6] = b2;
  v[11] = c3;
  v[12] = d0;

  let (a2, b3, c0, d1) = g_scalar(v[2], v[7], v[8], v[13]);
  v[2] = a2;
  v[7] = b3;
  v[8] = c0;
  v[13] = d1;

  let (a3, b0, c1, d2) = g_scalar(v[3], v[4], v[9], v[14]);
  v[3] = a3;
  v[4] = b0;
  v[9] = c1;
  v[14] = d2;
}

/// Scalar reference implementation of the 2D BlaMka compression and optional XOR merge.
pub(crate) fn fill_block_scalar(prev: &Block, ref_block: &Block, out: &mut Block, xor_old: bool) {
  let mut r = [0u64; BLOCK_WORD];
  for ((dst, &p), &q) in r.iter_mut().zip(prev.iter()).zip(ref_block.iter()) {
    *dst = p ^ q;
  }
  let mut z = r;

  let (z_row_li, _) = z.as_chunks_mut::<ROW_WORD>();
  for row in z_row_li.iter_mut() {
    p_round_scalar(row);
  }

  let mut col_buf = [0u64; ROW_WORD];
  for col in 0..MATRIX_DIM {
    let off = col * 2;
    for row in 0..MATRIX_DIM {
      let base = row * ROW_WORD + off;
      col_buf[row * 2] = z[base];
      col_buf[row * 2 + 1] = z[base + 1];
    }
    p_round_scalar(&mut col_buf);
    for row in 0..MATRIX_DIM {
      let base = row * ROW_WORD + off;
      z[base] = col_buf[row * 2];
      z[base + 1] = col_buf[row * 2 + 1];
    }
  }

  if xor_old {
    for ((dst, &rv), &zv) in out.iter_mut().zip(r.iter()).zip(z.iter()) {
      *dst ^= rv ^ zv;
    }
  } else {
    for ((dst, &rv), &zv) in out.iter_mut().zip(r.iter()).zip(z.iter()) {
      *dst = rv ^ zv;
    }
  }
}

#[inline(always)]
fn f_blamka_simd<S: Simd>(a: u64x4<S>, b: u64x4<S>, mask_lo: u64x4<S>) -> u64x4<S> {
  let lo = (a & mask_lo) * (b & mask_lo);
  a + b + (lo << 1)
}

#[inline(always)]
fn rotr_simd<S: Simd>(v: u64x4<S>, shift: u32) -> u64x4<S> {
  (v >> shift) | (v << (64 - shift))
}

#[inline(always)]
fn g_simd<S: Simd>(
  a: u64x4<S>,
  b: u64x4<S>,
  c: u64x4<S>,
  d: u64x4<S>,
  mask_lo: u64x4<S>,
) -> (u64x4<S>, u64x4<S>, u64x4<S>, u64x4<S>) {
  let a = f_blamka_simd(a, b, mask_lo);
  let d = rotr_simd(d ^ a, 32);
  let c = f_blamka_simd(c, d, mask_lo);
  let b = rotr_simd(b ^ c, 24);
  let a = f_blamka_simd(a, b, mask_lo);
  let d = rotr_simd(d ^ a, 16);
  let c = f_blamka_simd(c, d, mask_lo);
  let b = rotr_simd(b ^ c, 63);
  (a, b, c, d)
}

#[inline(always)]
fn p_round_simd<S: Simd>(simd: S, v: &mut [u64; ROW_WORD], mask_lo: u64x4<S>) {
  let (row_li, _) = v.as_chunks::<4>();
  let r0 = u64x4::load_array_ref(simd, &row_li[0]);
  let r1 = u64x4::load_array_ref(simd, &row_li[1]);
  let r2 = u64x4::load_array_ref(simd, &row_li[2]);
  let r3 = u64x4::load_array_ref(simd, &row_li[3]);

  let (r0, r1, r2, r3) = g_simd(r0, r1, r2, r3, mask_lo);

  let r1 = r1.slide::<1>(r1);
  let r2 = r2.slide::<2>(r2);
  let r3 = r3.slide::<3>(r3);

  let (r0, r1, r2, r3) = g_simd(r0, r1, r2, r3, mask_lo);

  let r1 = r1.slide::<3>(r1);
  let r2 = r2.slide::<2>(r2);
  let r3 = r3.slide::<1>(r3);

  let (out_li, _) = v.as_chunks_mut::<4>();
  r0.store_array(&mut out_li[0]);
  r1.store_array(&mut out_li[1]);
  r2.store_array(&mut out_li[2]);
  r3.store_array(&mut out_li[3]);
}

#[inline(always)]
fn fill_block_simd_with_mask<S: Simd>(
  simd: S,
  mask_lo: u64x4<S>,
  prev: &Block,
  ref_block: &Block,
  out: &mut Block,
  xor_old: bool,
) {
  let mut r = [0u64; BLOCK_WORD];
  let mut z = [0u64; BLOCK_WORD];

  let (p_li, _) = prev.as_chunks::<4>();
  let (q_li, _) = ref_block.as_chunks::<4>();
  let (r_li, _) = r.as_chunks_mut::<4>();
  let (z_li, _) = z.as_chunks_mut::<4>();
  for (((vp, vq), vr), vz) in p_li
    .iter()
    .zip(q_li.iter())
    .zip(r_li.iter_mut())
    .zip(z_li.iter_mut())
  {
    let x = u64x4::load_array_ref(simd, vp) ^ u64x4::load_array_ref(simd, vq);
    x.store_array(vr);
    x.store_array(vz);
  }

  let (z_row_li, _) = z.as_chunks_mut::<ROW_WORD>();
  for row in z_row_li.iter_mut() {
    p_round_simd(simd, row, mask_lo);
  }

  let mut col_buf = [0u64; ROW_WORD];
  for col in 0..MATRIX_DIM {
    let off = col * 2;
    for row in 0..MATRIX_DIM {
      let base = row * ROW_WORD + off;
      col_buf[row * 2] = z[base];
      col_buf[row * 2 + 1] = z[base + 1];
    }
    p_round_simd(simd, &mut col_buf, mask_lo);
    for row in 0..MATRIX_DIM {
      let base = row * ROW_WORD + off;
      z[base] = col_buf[row * 2];
      z[base + 1] = col_buf[row * 2 + 1];
    }
  }

  let (r_li, _) = r.as_chunks::<4>();
  let (z_li, _) = z.as_chunks::<4>();
  let (out_li, _) = out.as_chunks_mut::<4>();
  if xor_old {
    for ((vr, vz), vo) in r_li.iter().zip(z_li.iter()).zip(out_li.iter_mut()) {
      let cur = u64x4::load_array_ref(simd, vo);
      let next = cur ^ u64x4::load_array_ref(simd, vr) ^ u64x4::load_array_ref(simd, vz);
      next.store_array(vo);
    }
  } else {
    for ((vr, vz), vo) in r_li.iter().zip(z_li.iter()).zip(out_li.iter_mut()) {
      let next = u64x4::load_array_ref(simd, vr) ^ u64x4::load_array_ref(simd, vz);
      next.store_array(vo);
    }
  }
}

/// Runs all memory-hard passes over `buf` with a single runtime `fearless_simd` dispatch.
pub(crate) fn run_passes_simd(
  buf: &mut [Block],
  n_block: usize,
  pass_n: u32,
  data_dependent: bool,
) {
  let level = simd_level();
  dispatch!(level, simd => run_passes_simd_impl(simd, buf, n_block, pass_n, data_dependent));
}

#[inline(always)]
fn run_passes_simd_impl<S: Simd>(
  simd: S,
  buf: &mut [Block],
  n_block: usize,
  pass_n: u32,
  data_dependent: bool,
) {
  let mask_lo = u64x4::splat(simd, LO_MASK);
  for pass in 0..pass_n {
    let start = if pass == 0 { 2 } else { 0 };
    let xor_old = pass > 0;
    for idx in start..n_block {
      let prev_idx = if idx == 0 { n_block - 1 } else { idx - 1 };
      let prev_word = buf[prev_idx][0];
      let j = crate::graph::ref_idx(pass, idx, n_block, prev_word, data_dependent);
      let prev_buf = buf[prev_idx];
      let ref_buf = buf[j];
      fill_block_simd_with_mask(simd, mask_lo, &prev_buf, &ref_buf, &mut buf[idx], xor_old);
    }
  }
}

/// Runs all memory-hard passes over `buf` using the scalar reference kernel.
pub(crate) fn run_passes_scalar(
  buf: &mut [Block],
  n_block: usize,
  pass_n: u32,
  data_dependent: bool,
) {
  for pass in 0..pass_n {
    let start = if pass == 0 { 2 } else { 0 };
    let xor_old = pass > 0;
    for idx in start..n_block {
      let prev_idx = if idx == 0 { n_block - 1 } else { idx - 1 };
      let prev_word = buf[prev_idx][0];
      let j = crate::graph::ref_idx(pass, idx, n_block, prev_word, data_dependent);
      let prev_buf = buf[prev_idx];
      let ref_buf = buf[j];
      fill_block_scalar(&prev_buf, &ref_buf, &mut buf[idx], xor_old);
    }
  }
}
