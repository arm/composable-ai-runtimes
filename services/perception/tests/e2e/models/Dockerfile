# syntax=docker/dockerfile:1
# SPDX-FileCopyrightText: Copyright 2026 Arm Limited and/or its affiliates <open-source-office@arm.com>
# SPDX-License-Identifier: Apache-2.0

FROM docker.io/library/python:3.13.17-slim-trixie@sha256:19ed48e5e9c132082510ba9efb11bc2098d582f610374670fa30b6b17026617b

ARG OPK_REVISION=ff9fed40dd80dcbf962058b2469f2cf9120fba11
ARG MODEL_REVISION=de7e3b272d58269278b23a33cb6517be860ca2c3

WORKDIR /model-package/yolo26n-320

ADD --checksum=sha256:5ef96b0fb479c3113721511338a9f43f4159582c7707fd0a5d6ef69cc224b3cc --chmod=644 \
    https://raw.githubusercontent.com/arm/open-perception-kit/${OPK_REVISION}/config/models/yolo26n-320/model.json model.json
ADD --checksum=sha256:b76d9f785d7fd782cb46aec370ec6fef76b4c7e189de95e13ac8c11c15891283 --chmod=644 \
    https://raw.githubusercontent.com/arm/open-perception-kit/${OPK_REVISION}/config/models/yolo26n-320/opchain.json opchain.json
ADD --checksum=sha256:a64a843197d4e7697c2d834d610fba88a7ebd81a62f39d1270ea7ad1aed687fc --chmod=644 \
    https://huggingface.co/Arm/yolo26n-320-int8-onnx-raspberrypi5/resolve/${MODEL_REVISION}/yolo26n_raspberry_onnx_optimized.onnx yolo26n_raspberry_onnx_optimized.onnx

WORKDIR /model-package/byom-blazeface

ADD --checksum=sha256:8b5f81b8f584a80bba04b9d64e701a182dfd43e608cb7fb1b4a69d86deae95f5 --chmod=644 \
    https://raw.githubusercontent.com/arm/open-perception-kit/${OPK_REVISION}/LICENSE LICENSE
ADD --checksum=sha256:1f1d7130bf161febba4a1a62f55f8410ce23f0bebe9575e2006f31650bc456d1 --chmod=644 \
    https://raw.githubusercontent.com/arm/open-perception-kit/${OPK_REVISION}/NOTICE NOTICE
ADD --checksum=sha256:50493f404839aac13ffb0c11d2b65a66ece5714a327b9e1e3f8857a890afc327 --chmod=644 \
    https://raw.githubusercontent.com/arm/open-perception-kit/${OPK_REVISION}/development/examples/byom-blazeface/model.json model.json
ADD --checksum=sha256:b3fa91a18c79cb1efec74d7249ca48102f9fa55c6edd4b6ba021ac7e5d106260 --chmod=644 \
    https://raw.githubusercontent.com/arm/open-perception-kit/${OPK_REVISION}/development/examples/byom-blazeface/opchain.json opchain.json
ADD --checksum=sha256:9b09bd154362f5b39db86dc3fb9d61a1038e0ca93cf139fdc7504ad8fa736388 --chmod=644 \
    https://raw.githubusercontent.com/arm/open-perception-kit/${OPK_REVISION}/development/examples/byom-blazeface/postprocess.py postprocess.py
ADD --checksum=sha256:02a04d5d37c3558dc4d5274f7f8f0f0f01ac94e46c5ffb2cee82395d47e23181 --chmod=644 \
    https://huggingface.co/fernandotonon/QtMeshEditor-blazeface-onnx/resolve/50f2c66ffbdf84beae8c267df2b49e5c5a5162e9/face_detector.onnx face_detector.onnx

WORKDIR /models

ENTRYPOINT ["cp", "-a", "/model-package/.", "/models/"]
