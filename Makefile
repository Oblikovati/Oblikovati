# SPDX-License-Identifier: GPL-2.0-only
export PATH := $(CURDIR)/.tools:$(HOME)/.cargo/bin:$(PATH)
CARGO ?= cargo

BUILD_CACHE ?= kache
KACHE_CONFIG ?= $(CURDIR)/.kache.toml
KACHE_GIT_DIR := $(shell git rev-parse --path-format=absolute --git-common-dir 2>/dev/null)
KACHE_CACHE_DIR ?= $(if $(KACHE_GIT_DIR),$(KACHE_GIT_DIR)/oblikovati-kache,$(CURDIR)/.cache/kache)
CACHED_TARGETS := gate gate-xvfb pr-ready app deps-check build test lint verify docs-lint doctor affected slice-audit git-check package release-check release-rehearse script-docs cache-stats
ifeq ($(BUILD_CACHE),kache)
$(CACHED_TARGETS): export RUSTC_WRAPPER ?= kache
$(CACHED_TARGETS): export KACHE_CONFIG := $(KACHE_CONFIG)
$(CACHED_TARGETS): export KACHE_CACHE_DIR := $(KACHE_CACHE_DIR)
else ifeq ($(BUILD_CACHE),off)
$(CACHED_TARGETS): export RUSTC_WRAPPER :=
else
$(error BUILD_CACHE=$(BUILD_CACHE): expected kache or off)
endif

.PHONY: tools doctor affected verify gate gate-xvfb pr-ready app deps-check build test lint docs-lint slice-audit git-check package release-check release-rehearse release-clean wasm-tools wasm-check wasm-build script-docs cache-stats cache-tools
tools:
	"$(CARGO)" xtask tools

doctor:
	"$(CARGO)" xtask doctor

affected:
	"$(CARGO)" xtask affected

verify:
	"$(CARGO)" xtask verify --affected

gate:
	"$(CARGO)" xtask gate

gate-xvfb:
	"$(CARGO)" xtask gate

pr-ready:
	"$(CARGO)" xtask pr-ready

app:
	"$(CARGO)" xtask app

deps-check:
	"$(CARGO)" xtask deps check

build:
	"$(CARGO)" xtask build

test:
	"$(CARGO)" xtask test

lint:
	"$(CARGO)" xtask lint

docs-lint:
	"$(CARGO)" xtask docs

slice-audit:
	"$(CARGO)" xtask slice-audit

git-check:
	"$(CARGO)" xtask git-check

package:
	"$(CARGO)" xtask release package "$(TARGET)" "$(VERSION)"

release-check:
	"$(CARGO)" xtask release preflight stable

release-rehearse:
	"$(CARGO)" xtask release rehearse

release-clean:
	"$(CARGO)" xtask release clean

script-docs:
	"$(CARGO)" xtask script-docs

cache-stats:
	kache stats --json

cache-tools:
	"$(CARGO)" xtask cache-tools

wasm-tools:
	"$(CARGO)" xtask wasm-tools

wasm-check:
	"$(CARGO)" xtask wasm-check

wasm-build:
	"$(CARGO)" xtask wasm-build
