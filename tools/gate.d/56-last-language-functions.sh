step "COBOL: vector and ABI utility replay"
cobc -x -free -Wall -Werror -I cobol/copy cobol/tests/utility.cob \
  target/release/libricemath_nbody_capi.a -ldl -lpthread -lm -o target/cobol/utility
target/cobol/utility
