#!/bin/sh

rustc -C opt-level=3 cmp.rs -o cmp && ./cmp
