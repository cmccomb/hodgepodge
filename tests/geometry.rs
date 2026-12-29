use hodgepodge::PlatonicSolid;

#[test]
fn solids_match_the_independent_incidence_table() {
    let rows: Vec<_> = include_str!("fixtures/platonic-solids.tsv")
        .lines()
        .collect();
    assert_eq!(PlatonicSolid::COUNT, 5);
    assert_eq!(rows.len(), PlatonicSolid::COUNT);
    for (solid, row) in PlatonicSolid::ALL.iter().zip(rows) {
        let actual = format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}",
            solid,
            solid.face_count(),
            solid.edge_count(),
            solid.vertex_count(),
            solid.sides_per_face(),
            solid.faces_per_vertex(),
            solid.dual(),
        );
        assert_eq!(actual, row);
    }
}

#[test]
fn every_solid_satisfies_euler_incidence_and_duality() {
    for &solid in PlatonicSolid::ALL {
        let faces = solid.face_count();
        let edges = solid.edge_count();
        let vertices = solid.vertex_count();
        assert_eq!(vertices + faces, edges + 2, "{solid}");
        assert_eq!(faces * solid.sides_per_face(), 2 * edges, "{solid}");
        assert_eq!(vertices * solid.faces_per_vertex(), 2 * edges, "{solid}");

        let dual = solid.dual();
        assert_eq!(dual.dual(), solid);
        assert_eq!(dual.face_count(), vertices);
        assert_eq!(dual.vertex_count(), faces);
        assert_eq!(dual.edge_count(), edges);
        assert_eq!(dual.sides_per_face(), solid.faces_per_vertex());
    }
}

#[test]
fn cube_has_one_canonical_name() {
    assert_eq!("cube".parse(), Ok(PlatonicSolid::Cube));
    assert_eq!(PlatonicSolid::Cube.as_str(), "Cube");
    assert!("Hexahedron".parse::<PlatonicSolid>().is_err());
}
