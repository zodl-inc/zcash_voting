//! Tests of the roots of empty subtrees.

use std::sync::OnceLock;

use vote_commitment_tree::incrementalmerkletree::{Hashable, Level};
use vote_commitment_tree::{poseidon_hash, Anchor, MerkleHashVote, TREE_DEPTH};
use voting_crypto_deps::{pasta_curves::Fp, Pallas};
use voting_traits::VotingCurve;

/// A curve with the field of [`Pallas`] and a different permutation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct OtherCurve;

impl VotingCurve for OtherCurve {
    type Base = Fp;

    fn poseidon_permute(state: &mut [Fp; 3]) {
        Pallas::poseidon_permute(state);
        state[0] += Fp::one();
    }

    fn vote_tree_empty_roots() -> &'static OnceLock<Vec<Fp>> {
        static ROOTS: OnceLock<Vec<Fp>> = OnceLock::new();
        &ROOTS
    }
}

/// The empty roots that the tree uses, from the leaf level to the root.
fn empty_roots<C: VotingCurve>() -> Vec<C::Base> {
    (0..=TREE_DEPTH)
        .map(|level| MerkleHashVote::<C>::empty_root(Level::from(level as u8)).inner())
        .collect()
}

/// The empty roots that follow from the definition of the tree's hash.
fn computed_empty_roots<C: VotingCurve<Base = Fp>>() -> Vec<Fp> {
    let leaf = poseidon_hash::<C>(Fp::zero(), Fp::zero());
    std::iter::successors(Some(leaf), |root| Some(poseidon_hash::<C>(*root, *root)))
        .take(TREE_DEPTH + 1)
        .collect()
}

fn assert_separate(pallas: Vec<Fp>, other: Vec<Fp>) {
    assert_eq!(pallas, computed_empty_roots::<Pallas>());
    assert_eq!(other, computed_empty_roots::<OtherCurve>());
    assert!(pallas.iter().zip(&other).all(|(a, b)| a != b));
}

#[test]
fn each_curve_has_its_own_empty_roots() {
    let pallas = empty_roots::<Pallas>();
    let other = empty_roots::<OtherCurve>();
    assert_separate(pallas, other);
}

#[test]
fn each_curve_has_its_own_empty_roots_in_the_other_order() {
    let other = empty_roots::<OtherCurve>();
    let pallas = empty_roots::<Pallas>();
    assert_separate(pallas, other);
}

/// A change of this value would make the tree disagree with the vote chain.
#[test]
fn empty_tree_root_is_unchanged() {
    assert_eq!(
        hex(&Anchor::<Pallas>::empty_tree().to_bytes()),
        "58b1674a79c3e337e49f5e910a38ccfdb4a2c3de47e8778a0233035fb8ffc933"
    );
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
