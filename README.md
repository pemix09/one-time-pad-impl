Encryption Usage:

# if rust is installed:
cargo run -- --text-input-file=./plik-wejsciowy.txt --ciphered-output-file=./ciphered.txt --key-output-file=./key.txt

# if rust is not installed, use precompiled binary:
./one-time-pad-impl --text-input-file=../plik-wejsciowy.txt --ciphered-output-file=./ciphered.txt --key-output-file=./key.txt

Descryption Usage:

# if rust is installed:
cargo run -- --text-output-file=./plik-wejsciowy-odszyfrowany.txt --ciphered-input-file=./ciphered.txt --key-input-file=./key.txt

# if rust is not installed, use precompiled binary:
./one-time-pad-impl --text-output-file=./plik-wejsciowy-odszyfrowany.txt --ciphered-input-file=./ciphered.txt --key-input-file=./key.txt