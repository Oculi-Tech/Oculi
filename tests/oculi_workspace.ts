import * as anchor from "@coral-xyz/anchor";
import { assert } from "chai";
import { PublicKey, Transaction, TransactionInstruction } from "@solana/web3.js";
import BN from "bn.js";

describe("oculi workspace", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const programId = new PublicKey("Bhf9E7kVVCavZHoy38hCB9vRMRDDSESRXVhDpRvAPErx");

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

    // Decode the Oculi custom payload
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

    // Read string "swap_executed"
    const eventName = buffer.subarray(offset, offset + strLen).toString("utf-8");
    offset += strLen;

    // Read data array length
    const dataLen = buffer.readUInt32LE(offset);
    offset += 4;

    // Now decode SwapExecuted struct manually (amount: u64 LE, user: 32 bytes)
    const amountBuf = buffer.subarray(offset, offset + 8);
    const decodedAmount = new BN(amountBuf, "le").toNumber();
    offset += 8;

    const pubkeyBuf = buffer.subarray(offset, offset + 32);
    const decodedUser = new PublicKey(pubkeyBuf).toBase58();
    offset += 32;

    const parsedLog = {
      logLevel: levels[logLevelIndex],
      eventName: eventName,
      data: { 
        amount: decodedAmount, 
        user: decodedUser 
      }
    };

    console.log("Decoded Oculi Log:");
    console.log(JSON.stringify(parsedLog, null, 2));

    // Assert that the msg being logged matches exactly what was passed in
    assert.equal(parsedLog.eventName, "swap_executed", "Event name should match");
    assert.equal(parsedLog.data.amount, amount.toNumber(), "Amount should match");
    assert.equal(parsedLog.data.user, user.toBase58(), "User should match");
  });
});
