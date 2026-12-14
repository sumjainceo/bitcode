# BCIP-3 — Bitcoin anchoring of issuance epochs

<pre>
  BCIP:      3
  Title:     Bitcoin anchoring of issuance epochs
  Layer:     Consensus-adjacent
  Status:    Draft
  Type:      Standards Track
  Created:   2026-12-14
  License:   Apache-2.0
  Requires:  BCIP-2
</pre>


Manifests are grouped into **epochs**. Each epoch's manifest digests form a
Merkle tree whose root is written to Bitcoin.

## Merkle tree

| Node | Hash |
| --- | --- |
| leaf | `SHA256(0x00 ‖ data)` |
| inner | `SHA256(0x01 ‖ left ‖ right)` |
| odd last node | promoted unchanged |

Domain separation prevents a leaf from being passed off as an inner node, and
promoting (instead of duplicating) the odd node avoids the duplicate-leaf
ambiguity of Bitcoin's own transaction tree.

## Payload

```text
offset  size  field
0       4     "BTCD"
4       1     version 0x01
5       4     epoch (big-endian)
9       32    merkle root
```

Script: `6a 29 <41 bytes>` — `OP_RETURN OP_PUSHBYTES_41`. 41 bytes is well
under the 80-byte standardness limit, so anchors relay through default nodes.

Example from the test vectors (epoch 17, leaves `a…e`):

```text
6a29425443440100000011fe14a5426fbd70c0fa73f52342afed0da0bd23c4838662ccf6b88a3070ead97b
```

## Recording the anchor on Solana

After the Bitcoin transaction confirms, the anchor authority calls
`record_anchor(epoch, root, btc_txid, btc_height, manifests)`. Epochs must be
strictly sequential. Anyone can then prove a token was anchored:

1. read `BitcodeToken.manifest_digest`,
2. fetch the Merkle proof from the anchoring service,
3. verify it against `Epoch.root`,
4. look up `btc_txid` on any Bitcoin explorer and compare the `OP_RETURN`.

```bash
bitcode anchor --epoch 17 --leaves <digest1>,<digest2>,...
```
