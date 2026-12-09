# syntax=docker/dockerfile:1
# SPDX-License-Identifier: GPL-2.0-only

FROM nginxinc/nginx-unprivileged:1.27-alpine

COPY deploy/web/nginx/default.conf /etc/nginx/conf.d/default.conf
# Copy every browser asset by glob, not by name: a fixed list silently dropped the add-in host
# files added in #4199 (addin-host.js, addin-worker.js, wasm_exec.js), and nginx's index.html
# fallback then served HTML for the missing module, so the orchestrator worker failed to boot.
COPY web/*.html web/*.css web/*.js /usr/share/nginx/html/
COPY --chown=nginx:nginx web/pkg /usr/share/nginx/html/pkg
RUN gzip -9 -k /usr/share/nginx/html/pkg/oblikovati_web_bg.wasm /usr/share/nginx/html/pkg/oblikovati_web.js

EXPOSE 8080
