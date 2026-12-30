//! Geometry datasets and their combinatorial properties.

dataset_enum! {
    /// The five convex regular polyhedra, in order of increasing face count.
    ///
    /// `Cube` is the canonical name for the regular hexahedron.
    pub enum PlatonicSolid {
        /// Four triangular faces.
        Tetrahedron,
        /// Six square faces.
        Cube,
        /// Eight triangular faces.
        Octahedron,
        /// Twelve regular pentagonal faces.
        Dodecahedron,
        /// Twenty regular triangular faces.
        Icosahedron,
    }
}

impl PlatonicSolid {
    /// Number of faces.
    #[must_use]
    pub const fn face_count(self) -> u8 {
        match self {
            Self::Tetrahedron => 4,
            Self::Cube => 6,
            Self::Octahedron => 8,
            Self::Dodecahedron => 12,
            Self::Icosahedron => 20,
        }
    }

    /// Number of edges, each shared by two faces.
    #[must_use]
    pub const fn edge_count(self) -> u8 {
        self.face_count() * self.sides_per_face() / 2
    }

    /// Number of vertices.
    #[must_use]
    pub const fn vertex_count(self) -> u8 {
        self.dual().face_count()
    }

    /// Number of sides of each regular polygonal face.
    #[must_use]
    pub const fn sides_per_face(self) -> u8 {
        match self {
            Self::Tetrahedron | Self::Octahedron | Self::Icosahedron => 3,
            Self::Cube => 4,
            Self::Dodecahedron => 5,
        }
    }

    /// Number of faces meeting at each vertex.
    #[must_use]
    pub const fn faces_per_vertex(self) -> u8 {
        self.dual().sides_per_face()
    }

    /// The regular solid obtained by exchanging faces and vertices.
    ///
    /// Applying this operation twice returns the original solid.
    #[must_use]
    pub const fn dual(self) -> Self {
        match self {
            Self::Tetrahedron => Self::Tetrahedron,
            Self::Cube => Self::Octahedron,
            Self::Octahedron => Self::Cube,
            Self::Dodecahedron => Self::Icosahedron,
            Self::Icosahedron => Self::Dodecahedron,
        }
    }
}
