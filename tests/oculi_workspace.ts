import * as anchor from "@coral-xyz/anchor";
import { assert } from "chai";
import { PublicKey, Transaction, TransactionInstruction } from "@solana/web3.js";
import BN from "bn.js";

/**
 * Decodes Oculi's self-describing wire format — the payload `log!` builds.
 * No schema required: field names and type tags are embedded inline.
 *
 * Wire format:
 *   [field_count: u8]
 *   repeated field_count times:
 *     [key_len: u8][key: utf8 bytes]
 *     [type_tag: u8]
 *     [value: fixed-width bytes, shape depends on type_tag]
 */
function decodeOculiPayload(bytes: Buffer): Record<string, unknown> {
  let offset = 0;
  const fieldCount = bytes.readUInt8(offset);
  offset += 1;

  const result: Record<string, unknown> = {};

  for (let i = 0; i < fieldCount; i++) {
    const keyLen = bytes.readUInt8(offset);
    offset += 1;
    const key = bytes.subarray(offset, offset + keyLen).toString("utf-8");
    offset += keyLen;

    const typeTag = bytes.readUInt8(offset);
    offset += 1;

    switch (typeTag) {
      case 0: // u8
        result[key] = bytes.readUInt8(offset);
        offset += 1;
        break;
      case 1: // u16
        result[key] = bytes.readUInt16LE(offset);
        offset += 2;
        break;
      case 2: // u32
        result[key] = bytes.readUInt32LE(offset);
        offset += 4;
        break;
      case 3: // u64 (string, avoids JS precision loss)
        result[key] = bytes.readBigUInt64LE(offset).toString();
        offset += 8;
        break;
      case 4: {
        // u128 (string)
        const lo = bytes.readBigUInt64LE(offset);
        const hi = bytes.readBigUInt64LE(offset + 8);
        result[key] = ((hi << 64n) | lo).toString();
        offset += 16;
        break;
      }
      case 5: // i8
        result[key] = bytes.readInt8(offset);
        offset += 1;
        break;
      case 6: // i16
        result[key] = bytes.readInt16LE(offset);
        offset += 2;
        break;
      case 7: // i32
        result[key] = bytes.readInt32LE(offset);
        offset += 4;
        break;
      case 8: // i64 (string)
        result[key] = bytes.readBigInt64LE(offset).toString();
        offset += 8;
        break;
      case 9: // bool
        result[key] = bytes.readUInt8(offset) === 1;
        offset += 1;
        break;
      case 10: {
        // string
        const len = bytes.readUInt32LE(offset);
        offset += 4;
        result[key] = bytes.subarray(offset, offset + len).toString("utf-8");
        offset += len;
        break;
      }
      case 11: {
        // pubkey (base58)
        const pkBytes = bytes.subarray(offset, offset + 32);
        result[key] = new PublicKey(pkBytes).toBase58();
        offset += 32;
        break;
      }
      default:
        throw new Error(`Unknown Oculi type tag: ${typeTag}`);
    }
  }

  return result;
}

describe("oculi workspace", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const programId = new PublicKey("A9JmauNdWCwE28QagA7stEGiKTBMXMxRnjY2zcy6M5bs");

  it("benchmarks msg! vs log!", async () => {
    const user = provider.wallet.publicKey;
    const amount = new BN(500);

    // Encode args: amount (u64, 8 bytes LE), user (Pubkey, 32 bytes)
    const amountBuffer = amount.toArrayLike(Buffer, "le", 8);
    const userBuffer = user.toBuffer();
    const dataBuffer = Buffer.concat([amountBuffer, userBuffer]);

    // msg! discriminator: 3ba92aff2a49e8bb
    const msgDiscriminator = Buffer.from("3ba92aff2a49e8bb", "hex");
    const ixMsg = new TransactionInstruction({
      programId,
      keys: [],
      data: Buffer.concat([msgDiscriminator, dataBuffer])
    });

    // oculi discriminator: 220cbe3cfed2c9ef
    const oculiDiscriminator = Buffer.from("220cbe3cfed2c9ef", "hex");
    const ixOculi = new TransactionInstruction({
      programId,
      keys: [],
      data: Buffer.concat([oculiDiscriminator, dataBuffer])
    });

    const sendTx = async (ix: TransactionInstruction) => {
      const tx = new Transaction().add(ix);
      return await provider.sendAndConfirm(tx, [], { commitment: "confirmed" });
    };

    console.log("Executing msg! transaction...");
    const txMsg = await sendTx(ixMsg);
    console.log(`msg! Signature: ${txMsg}`);
    
    console.log("Executing oculi transaction...");
    const txOculi = await sendTx(ixOculi);
    console.log(`oculi Signature: ${txOculi}`);
    
    const getComputeUnits = async (sig: string) => {
      const txDetails = await provider.connection.getTransaction(sig, {
        commitment: "confirmed",
        maxSupportedTransactionVersion: 0,
      });
      return txDetails?.meta?.computeUnitsConsumed || 0;
    };

    const msgCU = await getComputeUnits(txMsg);
    const oculiCU = await getComputeUnits(txOculi);

    console.log(`\n========================================`);
    console.log(`         Compute Unit Benchmark         `);
    console.log(`========================================`);
    console.log(`Standard msg!:     ${msgCU} CU`);
    console.log(`Oculi log!:        ${oculiCU} CU`);

    if (msgCU > oculiCU) {
      console.log(`Savings:           ${msgCU - oculiCU} CU (${(((msgCU - oculiCU) / msgCU) * 100).toFixed(2)}%) ✅`);
    } else {
      console.log(`NO SAVINGS: msg was cheaper or same.`);
    }
    console.log(`========================================\n`);

    // ----------------------------------------------------
    // Decode and Test the emitted Oculi data
    // ----------------------------------------------------
    const txDetails = await provider.connection.getTransaction(txOculi, {
      commitment: "confirmed",
      maxSupportedTransactionVersion: 0,
    });

    // Find the base64 encoded 'Program data: ' log from the validator logs
    const logs = txDetails?.meta?.logMessages || [];
    const dataLog = logs.find(log => log.includes("Program data: "));
    assert.isDefined(dataLog, "Oculi logs should include 'Program data: '");
    
    const base64Data = dataLog!.split("Program data: ")[1];

    // Decode the Oculi event envelope (Anchor/Borsh — unrelated to the
    // payload's own encoding) then the self-describing payload itself.
    const buffer = Buffer.from(base64Data, "base64");
    let offset = 0;

    // Skip the 8-byte discriminator
    offset += 8;

    // Read LogLevel (1 byte)
    const logLevelIndex = buffer.readUInt8(offset);
    offset += 1;
    const levels = ["Trace", "Debug", "Info", "Warn", "Error"];

    // Read string length (4 bytes LE)
    const strLen = buffer.readUInt32LE(offset);
    offset += 4;

    // Read the event name string
    const eventName = buffer.subarray(offset, offset + strLen).toString("utf-8");
    offset += strLen;

    // Read payload length (4 bytes LE)
    const payloadLen = buffer.readUInt32LE(offset);
    offset += 4;

    // Decode the payload schema-free — no knowledge of the SwapExecuted
    // struct is used here, only the generic field_count/key/type_tag/value
    // wire format that `log!` writes for every event.
    const payloadBytes = buffer.subarray(offset, offset + payloadLen);
    const payload = decodeOculiPayload(payloadBytes);

    const parsedLog = {
      logLevel: levels[logLevelIndex],
      eventName: eventName,
      payload,
    };

    console.log("Decoded Oculi Log:");
    console.log(JSON.stringify(parsedLog, null, 2));

    // Assert that the msg being logged matches exactly what was passed in
    assert.equal(parsedLog.eventName, "just log", "Event name should match");
    assert.equal(payload.amount, amount.toString(), "Amount should match (as string)");
    assert.equal(payload.user, user.toBase58(), "User should match");
    assert.equal(payload.str, "hello", "str field should match");
  });
});
