# syntax=docker/dockerfile:1
# SPDX-License-Identifier: GPL-2.0-only

FROM nginxinc/nginx-unprivileged:1.27-alpine

COPY deploy/distribution/nginx/default.conf /etc/nginx/conf.d/default.conf
COPY --chown=nginx:nginx dist-site/ /usr/share/nginx/html/

EXPOSE 8080
