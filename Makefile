# This file contains a make script for the GraphicsPlanetaryUnit application
#
# Author: Josh McIntyre
#

# This block defines makefile variables
BUILD_DIR=target/debug
RES_FILES=res/*.jpg

# This rule builds the application
# Here we are simply wrapping Rust's cargo tool
build:
	cargo build
	cp $(RES_FILES) $(BUILD_DIR)

# This rule cleans the build directory
clean: $(BUILD_DIR)
	rm -rf $(BUILD_DIR)
