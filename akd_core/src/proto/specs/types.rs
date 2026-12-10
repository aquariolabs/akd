// Copyright (c) Meta Platforms, Inc. and affiliates.
//
// This source code is dual-licensed under either the MIT license found in the
// LICENSE-MIT file in the root directory of this source tree or the Apache
// License, Version 2.0 found in the LICENSE-APACHE file in the root directory
// of this source tree. You may select, at your option, one of the above-listed licenses.

//! The messages of `types.proto`, written out for prost. Field numbers, types and
//! labels match the spec one to one, and proto2 repeated scalars stay unpacked, so the
//! bytes on the wire are the same as before.

macro_rules! has {
    ($message:ident { $($has:ident => $field:ident),* $(,)? }) => {
        impl $message {
            $(
                #[doc = concat!("Whether `", stringify!($field), "` is set")]
                pub fn $has(&self) -> bool {
                    self.$field.is_some()
                }
            )*
        }
    };
}

/// NodeLabel represents the label of a history tree node in the AKD tree with a
/// supplied label-length and label value (location)
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct NodeLabel {
    /// The label value
    #[prost(bytes = "vec", optional, tag = "1")]
    pub label_val: Option<Vec<u8>>,
    /// The label length
    #[prost(uint32, optional, tag = "2")]
    pub label_len: Option<u32>,
}
has!(NodeLabel { has_label_val => label_val, has_label_len => label_len });

/// Element of an AZKS which contains a label and value
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct AzksElement {
    /// The label
    #[prost(message, optional, tag = "1")]
    pub label: Option<NodeLabel>,
    /// The value
    #[prost(bytes = "vec", optional, tag = "2")]
    pub value: Option<Vec<u8>>,
}
has!(AzksElement { has_value => value });

/// Represents a specific level of the tree with the parental sibling and the direction
/// of the parent for use in tree hash calculations
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct SiblingProof {
    /// The label
    #[prost(message, optional, tag = "1")]
    pub label: Option<NodeLabel>,
    /// The siblings
    #[prost(message, repeated, tag = "2")]
    pub siblings: Vec<AzksElement>,
    /// The direction
    #[prost(uint32, optional, tag = "3")]
    pub direction: Option<u32>,
}
has!(SiblingProof { has_direction => direction });

/// Merkle proof of membership of a [`NodeLabel`] with a particular hash
/// value in the tree at a given epoch
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct MembershipProof {
    /// The label
    #[prost(message, optional, tag = "1")]
    pub label: Option<NodeLabel>,
    /// The hash value
    #[prost(bytes = "vec", optional, tag = "2")]
    pub hash_val: Option<Vec<u8>>,
    /// The sibling proofs
    #[prost(message, repeated, tag = "3")]
    pub sibling_proofs: Vec<SiblingProof>,
}
has!(MembershipProof { has_hash_val => hash_val });

/// Merkle Patricia proof of non-membership for a [`NodeLabel`] in the tree
/// at a given epoch.
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct NonMembershipProof {
    /// The label
    #[prost(message, optional, tag = "1")]
    pub label: Option<NodeLabel>,
    /// The longest prefix
    #[prost(message, optional, tag = "2")]
    pub longest_prefix: Option<NodeLabel>,
    /// The children of the longest prefix
    #[prost(message, repeated, tag = "3")]
    pub longest_prefix_children: Vec<AzksElement>,
    /// The membership proof of the longest prefix
    #[prost(message, optional, tag = "4")]
    pub longest_prefix_membership_proof: Option<MembershipProof>,
}

/// Proof that a given label was at a particular state at the given epoch.
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct LookupProof {
    /// The epoch
    #[prost(uint64, optional, tag = "1")]
    pub epoch: Option<u64>,
    /// The value
    #[prost(bytes = "vec", optional, tag = "2")]
    pub value: Option<Vec<u8>>,
    /// The version
    #[prost(uint64, optional, tag = "3")]
    pub version: Option<u64>,
    /// The VRF proof of existence
    #[prost(bytes = "vec", optional, tag = "4")]
    pub existence_vrf_proof: Option<Vec<u8>>,
    /// The existence proof
    #[prost(message, optional, tag = "5")]
    pub existence_proof: Option<MembershipProof>,
    /// The VRF proof of the marker
    #[prost(bytes = "vec", optional, tag = "6")]
    pub marker_vrf_proof: Option<Vec<u8>>,
    /// The marker proof
    #[prost(message, optional, tag = "7")]
    pub marker_proof: Option<MembershipProof>,
    /// The VRF proof of freshness
    #[prost(bytes = "vec", optional, tag = "8")]
    pub freshness_vrf_proof: Option<Vec<u8>>,
    /// The freshness proof
    #[prost(message, optional, tag = "9")]
    pub freshness_proof: Option<NonMembershipProof>,
    /// The commitment nonce
    #[prost(bytes = "vec", optional, tag = "10")]
    pub commitment_nonce: Option<Vec<u8>>,
}
has!(LookupProof {
    has_epoch => epoch,
    has_value => value,
    has_version => version,
    has_existence_vrf_proof => existence_vrf_proof,
    has_marker_vrf_proof => marker_vrf_proof,
    has_freshness_vrf_proof => freshness_vrf_proof,
    has_commitment_nonce => commitment_nonce,
});

/// The proof of one version of a key, as part of a history proof.
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct UpdateProof {
    /// The epoch
    #[prost(uint64, optional, tag = "1")]
    pub epoch: Option<u64>,
    /// The value
    #[prost(bytes = "vec", optional, tag = "2")]
    pub value: Option<Vec<u8>>,
    /// The version
    #[prost(uint64, optional, tag = "3")]
    pub version: Option<u64>,
    /// The VRF proof of existence
    #[prost(bytes = "vec", optional, tag = "4")]
    pub existence_vrf_proof: Option<Vec<u8>>,
    /// The existence proof
    #[prost(message, optional, tag = "5")]
    pub existence_proof: Option<MembershipProof>,
    /// The VRF proof of the previous version
    #[prost(bytes = "vec", optional, tag = "6")]
    pub previous_version_vrf_proof: Option<Vec<u8>>,
    /// The proof of the previous version
    #[prost(message, optional, tag = "7")]
    pub previous_version_proof: Option<MembershipProof>,
    /// The commitment nonce
    #[prost(bytes = "vec", optional, tag = "8")]
    pub commitment_nonce: Option<Vec<u8>>,
}
has!(UpdateProof {
    has_epoch => epoch,
    has_value => value,
    has_version => version,
    has_existence_vrf_proof => existence_vrf_proof,
    has_commitment_nonce => commitment_nonce,
});

/// The proof sent in response to a history query for a key.
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct HistoryProof {
    /// The update proofs
    #[prost(message, repeated, tag = "1")]
    pub update_proofs: Vec<UpdateProof>,
    /// The VRF proofs of past markers
    #[prost(bytes = "vec", repeated, tag = "2")]
    pub past_marker_vrf_proofs: Vec<Vec<u8>>,
    /// The existence proofs of past markers
    #[prost(message, repeated, tag = "3")]
    pub existence_of_past_marker_proofs: Vec<MembershipProof>,
    /// The VRF proofs of future markers
    #[prost(bytes = "vec", repeated, tag = "4")]
    pub future_marker_vrf_proofs: Vec<Vec<u8>>,
    /// The non-existence proofs of future markers
    #[prost(message, repeated, tag = "5")]
    pub non_existence_of_future_marker_proofs: Vec<NonMembershipProof>,
}

/// A proof that no leaves were changed or removed between epoch t and t + 1
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct SingleAppendOnlyProof {
    /// The inserted elements
    #[prost(message, repeated, tag = "1")]
    pub inserted: Vec<AzksElement>,
    /// The unchanged nodes
    #[prost(message, repeated, tag = "2")]
    pub unchanged_nodes: Vec<AzksElement>,
}

/// A proof that no nodes were changed from epochs[0] to epochs[end], epoch by epoch
#[derive(Clone, PartialEq, ::prost::Message)]
pub struct AppendOnlyProof {
    /// The proof for each step
    #[prost(message, repeated, tag = "1")]
    pub proofs: Vec<SingleAppendOnlyProof>,
    /// The epochs
    #[prost(uint64, repeated, packed = "false", tag = "2")]
    pub epochs: Vec<u64>,
}
