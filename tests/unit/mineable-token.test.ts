import * as anchor from '@project-serum/anchor';
import { Program } from '@project-serum/anchor';
import { PublicKey, SystemProgram } from '@solana/web3.js';
import { expect } from 'chai';
import { MineableToken } from '../../target/types/mineable_token';

describe('Mineable Token', () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.MineableToken as Program<MineableToken>;

  let mint: PublicKey;
  let minerStats: PublicKey;

  before(async () => {
    // Initialize mint
    const mintKeypair = anchor.web3.Keypair.generate();
    mint = mintKeypair.publicKey;

    await program.methods
      .initializeMint(9, 100, 1000000)
      .accounts({
        mint: mint,
        authority: provider.wallet.publicKey,
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
        rent: anchor.web3.SYSVAR_RENT_PUBKEY,
      })
      .signers([mintKeypair])
      .rpc();
  });

  it('should allow mining tokens', async () => {
    const [minerStatsPda] = PublicKey.findProgramAddressSync(
      [Buffer.from('miner'), provider.wallet.publicKey.toBuffer()],
      program.programId
    );

    const tx = await program.methods
      .mineTokens(new anchor.BN(1000))
      .accounts({
        mint: mint,
        miner: provider.wallet.publicKey,
        minerStats: minerStatsPda,
        mintAuthority: provider.wallet.publicKey,
        tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
      })
      .rpc();

    expect(tx).to.be.a('string');

    // Check miner stats
    const stats = await program.account.minerStats.fetch(minerStatsPda);
    expect(stats.totalMined.toNumber()).to.equal(1000);
    expect(stats.miningCount.toNumber()).to.equal(1);
  });

  it('should enforce mining cooldown', async () => {
    const [minerStatsPda] = PublicKey.findProgramAddressSync(
      [Buffer.from('miner'), provider.wallet.publicKey.toBuffer()],
      program.programId
    );

    try {
      await program.methods
        .mineTokens(new anchor.BN(1000))
        .accounts({
          mint: mint,
          miner: provider.wallet.publicKey,
          minerStats: minerStatsPda,
          mintAuthority: provider.wallet.publicKey,
          tokenProgram: anchor.utils.token.TOKEN_PROGRAM_ID,
        })
        .rpc();
      
      expect.fail('Should have thrown mining cooldown error');
    } catch (error) {
      expect(error.toString()).to.include('MiningCooldownNotElapsed');
    }
  });
});