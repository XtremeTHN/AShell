#!/bin/bash

while inotifywait -r -e modify,create,delete,move src/; do
    pkill amane-shell
    cargo run & disown
done
