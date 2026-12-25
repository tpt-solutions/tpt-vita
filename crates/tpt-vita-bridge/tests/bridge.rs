use tpt_vita_bridge::{
    map_hypothesis, parse_dosage, BondOrder, BridgeError, Hypothesis, MolecularGraph,
    ProteinSequence,
};

#[test]
fn parses_simple_chains() {
    let m = MolecularGraph::parse("CCO").unwrap();
    assert_eq!(m.heavy_atom_count(), 3);
    assert_eq!(m.bonds.len(), 2);
    assert_eq!(m.ring_count(), 0);
}

#[test]
fn benzene_ring_closure_is_aromatic_and_closed() {
    let m = MolecularGraph::parse("c1ccccc1").unwrap();
    assert_eq!(m.heavy_atom_count(), 6);
    assert_eq!(m.bonds.len(), 6);
    assert!(m.bonds.iter().all(|b| b.order == BondOrder::Aromatic));
    assert_eq!(m.ring_count(), 1);
}

#[test]
fn aspirin_has_nine_carbons_and_four_oxygens() {
    let m = MolecularGraph::parse("CC(=O)Oc1ccccc1C(=O)O").unwrap();
    let counts = m.element_counts();
    assert_eq!(counts["C"], 9);
    assert_eq!(counts["O"], 4);
    assert_eq!(m.heavy_atom_count(), 13);
    assert_eq!(m.ring_count(), 1);
    assert_eq!(
        m.bonds
            .iter()
            .filter(|b| b.order == BondOrder::Double)
            .count(),
        2
    );
}

#[test]
fn two_letter_halogens_are_not_split() {
    let m = MolecularGraph::parse("ClCBr").unwrap();
    assert_eq!(m.element_counts()["Cl"], 1);
    assert_eq!(m.element_counts()["Br"], 1);
    assert_eq!(m.element_counts()["C"], 1);
}

#[test]
fn bracket_atoms_keep_hydrogens_and_charge() {
    let m = MolecularGraph::parse("c1cc[nH]c1").unwrap();
    let nitrogen = m.atoms.iter().find(|a| a.element == "N").unwrap();
    assert_eq!(nitrogen.explicit_hydrogens, 1);
    assert!(nitrogen.aromatic);

    let m = MolecularGraph::parse("CC[NH3+]").unwrap();
    let n = m.atoms.last().unwrap();
    assert_eq!(n.explicit_hydrogens, 3);
    assert_eq!(n.charge, 1);
}

#[test]
fn disconnected_parts_and_percent_rings() {
    let m = MolecularGraph::parse("C.C").unwrap();
    assert_eq!(m.bonds.len(), 0);
    assert_eq!(m.ring_count(), 0);
    let m = MolecularGraph::parse("C%10CCC%10").unwrap();
    assert_eq!(m.ring_count(), 1);
}

#[test]
fn malformed_smiles_are_rejected_with_a_position() {
    for bad in ["C(C", "C)", "C1CC", "", "Q", "[C", "=C", "C[Xx]"] {
        assert!(
            matches!(MolecularGraph::parse(bad), Err(BridgeError::Smiles { .. })),
            "{bad:?} should fail"
        );
    }
}

#[test]
fn protein_sequence_is_validated_and_normalized() {
    let s = ProteinSequence::parse("mk t\nLLV").unwrap();
    assert_eq!(s.as_str(), "MKTLLV");
    assert_eq!(
        s.composition().iter().find(|(c, _)| *c == 'L').unwrap().1,
        2
    );
}

#[test]
fn protein_sequence_rejects_non_standard_letters() {
    let err = ProteinSequence::parse("MKXL").unwrap_err();
    assert_eq!(
        err,
        BridgeError::InvalidResidue {
            position: 2,
            residue: 'X'
        }
    );
    assert_eq!(
        ProteinSequence::parse("  ").unwrap_err(),
        BridgeError::EmptySequence
    );
}

#[test]
fn dosage_vectors_parse_and_reject_bad_values() {
    assert_eq!(parse_dosage("0.5, 1.0 2.0").unwrap(), vec![0.5, 1.0, 2.0]);
    assert!(matches!(
        parse_dosage("1.0, -2"),
        Err(BridgeError::InvalidDosage { .. })
    ));
    assert!(matches!(
        parse_dosage("nan"),
        Err(BridgeError::InvalidDosage { .. })
    ));
    assert_eq!(parse_dosage(" , ").unwrap_err(), BridgeError::EmptyDosage);
}

#[test]
fn hypothesis_maps_to_prover_inputs() {
    let h = Hypothesis {
        smiles: "CC(=O)Oc1ccccc1C(=O)O".into(),
        sequence: Some("MKTLLV".into()),
        dosage: "0.9, 1.1".into(),
    };
    let input = map_hypothesis(&h).unwrap();
    assert_eq!(input.molecule.heavy_atom_count(), 13);
    assert_eq!(input.target_sequence.unwrap().len(), 6);
    assert_eq!(input.dose.lo, 0.9);
    assert_eq!(input.dose.hi, 1.1);
}

#[test]
fn bad_hypothesis_parts_are_reported() {
    let h = Hypothesis {
        smiles: "C(".into(),
        sequence: None,
        dosage: "1".into(),
    };
    assert!(matches!(
        map_hypothesis(&h),
        Err(BridgeError::Smiles { .. })
    ));
}
