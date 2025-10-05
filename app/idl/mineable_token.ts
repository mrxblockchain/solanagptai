export const mineableTokenIdl = {
  version: "0.1.0",
  name: "mineable_token",
  instructions: [
    {
      name: "initializeMint",
      accounts: [
        { name: "mint", isMut: true, isSigner: false },
        { name: "authority", isMut: true, isSigner: true },
        { name: "tokenProgram", isMut: false, isSigner: false },
        { name: "systemProgram", isMut: false, isSigner: false },
        { name: "rent", isMut: false, isSigner: false },
      ],
      args: [
        { name: "decimals", type: "u8" },
        { name: "transferFeeBasisPoints", type: "u16" },
        { name: "maximumFee", type: "u64" },
      ],
    },
    {
      name: "mineTokens",
      accounts: [
        { name: "mint", isMut: true, isSigner: false },
        { name: "minerTokenAccount", isMut: true, isSigner: false },
        { name: "mintAuthority", isMut: true, isSigner: true },
        { name: "miner", isMut: true, isSigner: true },
        { name: "minerStats", isMut: true, isSigner: false },
        { name: "tokenProgram", isMut: false, isSigner: false },
        { name: "systemProgram", isMut: false, isSigner: false },
      ],
      args: [
        { name: "amount", type: "u64" },
      ],
    },
  ],
  accounts: [
    {
      name: "MinerStats",
      type: {
        kind: "struct",
        fields: [
          { name: "lastMinedTimestamp", type: "i64" },
          { name: "totalMined", type: "u64" },
          { name: "miningCount", type: "u64" },
        ],
      },
    },
  ],
  events: [
    {
      name: "MinedEvent",
      fields: [
        { name: "miner", type: "publicKey" },
        { name: "amount", type: "u64" },
        { name: "timestamp", type: "i64" },
      ],
    },
  ],
  errors: [
    {
      code: 6000,
      name: "MiningCooldownNotElapsed",
      msg: "Mining cooldown period has not elapsed",
    },
  ],
} as const;