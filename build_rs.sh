#!/bin/bash

BUILD_DIR="build"
WORK_DIR=$(pwd)

# Build FUKConverter
PREFIX="fukconverter"
OUT_DIR="${WORK_DIR}/${BUILD_DIR}/${PREFIX}"
mkdir -p $OUT_DIR
cd rs_apps/FukWeb/fuk-web
trunk build --release
cp dist/* $OUT_DIR
cd $WORK_DIR

# Build FUKEditor
PREFIX="fukeditor"
OUT_DIR="${WORK_DIR}/${BUILD_DIR}/${PREFIX}"
mkdir -p $OUT_DIR
cd rs_apps/FukWeb/fuk-viewer
trunk build --release
cp dist/* $OUT_DIR
cd $WORK_DIR

# Build EDF4.1 Checklist
PREFIX="edf4checklist"
OUT_DIR="${WORK_DIR}/${BUILD_DIR}/${PREFIX}"
mkdir -p $OUT_DIR
cd rs_apps/Checklist/edf4
trunk build --release
cp dist/* $OUT_DIR
cd $WORK_DIR
