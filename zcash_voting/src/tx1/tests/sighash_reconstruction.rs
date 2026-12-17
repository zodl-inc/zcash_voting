//! The LRZ wallet stack rebuilds the TX1 signature digest from the effects alone.
//!
//! Vote-chain verifiers do the same: they rebuild the version 6 / NU6.3 digest from
//! `tx1_effects` and check the delegation signature against it. The fixture's digest was
//! recorded before the LRZ backend moved to another librustzcash generation, so this test
//! fails if a later generation computes a different digest for the fixed TX1 profile.

use nonempty::NonEmpty;

use super::*;
use crate::backend::orchard::{
    bundle::{BundleVersion, EffectsOnly as IronwoodEffectsOnly, Flags},
    note::{ExtractedNoteCommitment, Nullifier, TransmittedNoteCiphertext},
    note_encryption::NoteCiphertextBytes,
    value::ValueCommitment,
    Action, Bundle,
};
use crate::backend::zcash_primitives::transaction::{
    coinbase::Coinbase,
    sighash::{PrecomputedSighashData, SignableInput},
    EffectsOnly, TransactionData,
};
use zcash_protocol::{consensus::BlockHeight, value::ZatBalance};

/// Reads `N` bytes of one action's effects at `offset`.
fn field<const N: usize>(action_effects: &[u8], offset: usize) -> [u8; N] {
    action_effects[offset..offset + N].try_into().unwrap()
}

#[test]
fn lrz_rebuilds_the_fixture_sighash_from_the_effects() {
    let fixture: Tx1EffectsFixture = serde_json::from_str(include_str!(
        "../../../test-vectors/delegation_tx1_effects_v1.json"
    ))
    .unwrap();
    let effects = BASE64_STANDARD.decode(&fixture.tx1_effects).unwrap();
    validate_tx1_effects(&effects).unwrap();
    let action_start = 1 + (fixture.action_index * TX1_ACTION_EFFECTS_LEN);
    let action_effects = &effects[action_start..action_start + TX1_ACTION_EFFECTS_LEN];

    // Layout: cv_net || nullifier || rk || cmx || ephemeral_key || enc_ciphertext ||
    // out_ciphertext.
    let cv_net = ValueCommitment::from_bytes(&field::<32>(action_effects, 0)).unwrap();
    let nullifier = Nullifier::from_bytes(&field::<32>(action_effects, 32)).unwrap();
    let rk = VerificationKey::<SpendAuth>::try_from(field::<32>(action_effects, 64)).unwrap();
    let cmx = ExtractedNoteCommitment::from_bytes(&field::<32>(action_effects, 96)).unwrap();
    let encrypted_note = TransmittedNoteCiphertext {
        epk_bytes: field::<32>(action_effects, 128),
        enc_ciphertext: NoteCiphertextBytes {
            0: field::<TX1_ENC_CIPHERTEXT_LEN>(action_effects, 160),
        },
        out_ciphertext: field::<TX1_OUT_CIPHERTEXT_LEN>(
            action_effects,
            160 + TX1_ENC_CIPHERTEXT_LEN,
        ),
    };
    let action = Action::from_parts(nullifier, rk, cmx, encrypted_note, cv_net, ()).unwrap();

    let bundle_version = BundleVersion::ironwood_v3();
    let bundle = Bundle::from_parts(
        NonEmpty::new(action),
        Flags::from_byte(fixture.bundle_flags, bundle_version).unwrap(),
        ZatBalance::from_i64(fixture.value_balance_zat).unwrap(),
        // A version 6 signature does not commit to the anchor.
        None,
        IronwoodEffectsOnly,
        bundle_version,
    )
    .unwrap();
    let transaction = TransactionData::<EffectsOnly>::from_parts_v6(
        TX1_CONSENSUS_BRANCH_ID,
        fixture.lock_time,
        BlockHeight::from_u32(fixture.expiry_height),
        None,
        None,
        None,
        Some(bundle),
    );

    // TX1 has no transparent bundle, so the transparent context is never read. `Coinbase`
    // is the context without spent outputs that `zcash_primitives` itself provides.
    let Ok(sighash_data) =
        PrecomputedSighashData::new_zip244_with_context(transaction, &(), &Coinbase)
    else {
        panic!("the fixed TX1 profile is a version 6 transaction");
    };
    let sighash = sighash_data
        .signature_hash(&SignableInput::Shielded)
        .unwrap();

    assert_eq!(sighash.as_ref(), &decode_array::<32>(&fixture.sighash));
}
