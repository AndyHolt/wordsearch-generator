export function randomSeed(): string {
  const values = crypto.getRandomValues(new Uint32Array(2));

  const seed = (BigInt(values[0]) << 32n) | BigInt(values[1]);

  return seed.toString();
}
