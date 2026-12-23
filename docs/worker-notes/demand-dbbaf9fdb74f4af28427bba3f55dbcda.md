Fix the reported Python type errors in the plain API generator.
Preserve the existing API pins and generated documentation behavior.
Run the focused generator checks and the declared project gate.
Reproduced all three Pyright errors; replaced the precision decorator with a scoped context and made seam formatting explicitly return strings. Checking lint, regeneration, and API tests next.
