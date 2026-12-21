// SPDX-FileCopyrightText: 2026 polygon_unionfind contributors
//
// SPDX-License-Identifier: MIT OR Apache-2.0

use alloc::vec::Vec;
use core::{iter::Map, slice::Iter};
use i_overlay::i_float::int::point::IntPoint;
use numlike::convert::{CastFrom, CastInto};
use numlike::types::Vector2;
use rstared::{AABB, Envelope, primitives::Rectangle};

use crate::Scalar;

pub trait Contours<K> {
    type ContourIter<'a>: Iterator<Item = &'a [Vector2<K>]>
    where
        Self: 'a,
        K: 'a;

    fn exterior(&self) -> &[Vector2<K>];
    fn interiors<'a>(&'a self) -> Self::ContourIter<'a>;

    fn contours<'a>(&'a self) -> impl Iterator<Item = &'a [Vector2<K>]> + 'a
    where
        K: 'a,
    {
        core::iter::once(self.exterior()).chain(self.interiors())
    }
}

pub(crate) fn rectangle_from_polygon<K: Scalar, P: Contours<K>>(
    polygon: &P,
) -> Rectangle<Vector2<K>> {
    Rectangle::from_aabb(
        polygon
            .exterior()
            .iter()
            .fold(AABB::new_empty(), |aabb, vertex| {
                aabb.merged(&AABB::from_point(vertex.clone()))
            }),
    )
}

pub(crate) fn from_i_overlay_contour<K: CastFrom<i32>>(ring: &[IntPoint]) -> Vec<Vector2<K>> {
    ring.iter()
        .map(|vertex| [K::cast_from(vertex.x), K::cast_from(vertex.y)].into())
        .collect()
}

pub(crate) fn to_i_overlay_ring<K: Clone + CastInto<i32>>(ring: &[Vector2<K>]) -> Vec<IntPoint> {
    ring.iter()
        .map(|vertex| IntPoint::new(vertex.x.clone().cast_into(), vertex.y.clone().cast_into()))
        .collect()
}

pub(crate) fn to_i_overlay_shape<K: Clone + CastInto<i32>, P: Contours<K>>(
    polygon: &P,
) -> Vec<Vec<IntPoint>> {
    polygon.contours().map(to_i_overlay_ring).collect()
}

/// An index pointing to a polygon.
///
/// This is just a thin newtype wrapper over [`usize`] for clarity and to
/// disambiguate it from other index types. Use the [`index()`] method to access
/// the underlying index.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct PolygonId(usize);

impl PolygonId {
    /// Wrap a vertex index in a newtype struct.
    #[inline]
    pub fn new(id: usize) -> Self {
        Self(id)
    }

    /// Returns the underlying index.
    #[inline]
    pub fn index(self) -> usize {
        self.0
    }
}

#[derive(Clone, Debug)]
pub struct Polygon<K> {
    /// Polygon boundary.
    pub exterior: Vec<Vector2<K>>,
    /// Polygon interior rings.
    pub interiors: Vec<Vec<Vector2<K>>>,
}

impl<K> Contours<K> for Polygon<K> {
    type ContourIter<'a>
        = Map<Iter<'a, Vec<Vector2<K>>>, fn(&'a Vec<Vector2<K>>) -> &'a [Vector2<K>]>
    where
        K: 'a;

    fn exterior(&self) -> &[Vector2<K>] {
        self.exterior.as_slice()
    }

    fn interiors<'a>(&'a self) -> Self::ContourIter<'a> {
        self.interiors.iter().map(Vec::as_slice)
    }
}

#[derive(Clone, Debug)]
pub struct PolygonWithData<K, W = ()> {
    /// Polygon boundary.
    pub exterior: Vec<Vector2<K>>,
    /// Polygon interior rings.
    pub interiors: Vec<Vec<Vector2<K>>>,
    /// User-defined payload for this polygon.
    pub data: W,
}

impl<K, W> Contours<K> for PolygonWithData<K, W> {
    type ContourIter<'a>
        = Map<Iter<'a, Vec<Vector2<K>>>, fn(&'a Vec<Vector2<K>>) -> &'a [Vector2<K>]>
    where
        K: 'a,
        W: 'a;

    fn exterior(&self) -> &[Vector2<K>] {
        self.exterior.as_slice()
    }

    fn interiors<'a>(&'a self) -> Self::ContourIter<'a> {
        self.interiors.iter().map(Vec::as_slice)
    }
}
