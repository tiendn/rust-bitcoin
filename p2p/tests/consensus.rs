// SPDX-License-Identifier: CC0-1.0

// Tests for p2p::consensus helpers via public APIs.

use bitcoin::consensus::encode::{self, Decodable, Encodable, ParseError};

#[test]
fn parse_failed_error_is_exposed_via_bloomflags_decode() {
	// 3 is not a valid BloomFlags discriminant; decoding should yield Parse(ParseFailed(...)).
	use bitcoin_p2p_messages::message_bloom::BloomFlags;

	let mut bytes: &[u8] = &[3u8];
	let err = BloomFlags::consensus_decode(&mut bytes).expect_err("expected parse error");
	match err {
		encode::Error::Parse(ParseError::ParseFailed(msg)) => assert_eq!(msg, "unknown bloom flag"),
		other => panic!("unexpected error: {:?}", other),
	}
}

#[cfg(feature = "std")]
#[test]
fn consensus_encode_with_size_is_used_by_addrv2_encode() {
	use bitcoin_p2p_messages::address::AddrV2;

	let addr = AddrV2::Unknown(99u8, vec![0xAA, 0xBB, 0xCC, 0xDD]);
	let mut buf = Vec::<u8>::new();

	let written = addr.consensus_encode(&mut buf).expect("encode must succeed");

	// AddrV2::Unknown encodes: network_id (u8) + compactsize(len) + data bytes
	let expected: Vec<u8> = vec![99u8, 4u8, 0xAA, 0xBB, 0xCC, 0xDD];
	assert_eq!(buf, expected);
	assert_eq!(written, expected.len());
} 