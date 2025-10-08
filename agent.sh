#!/usr/bin/env sh

docker run \
    -d \
    -e DD_API_KEY=${DD_API_KEY} \
    -e DD_APM_ENABLED=true \
    -e DD_APM_NON_LOCAL_TRAFFIC=true \
    -e DD_LOGS_ENABLED=true \
    -e DD_SITE=datadoghq.eu \
    -e DD_OTLP_CONFIG_LOGS_ENABLED=true \
    -e DD_OTLP_CONFIG_RECEIVER_PROTOCOLS_GRPC_ENDPOINT=0.0.0.0:4317 \
    -e DD_OTLP_CONFIG_RECEIVER_PROTOCOLS_HTTP_ENDPOINT=0.0.0.0:4318 \
    -p 127.0.0.1:8126:8126/tcp \
    -p 127.0.0.1:8125:8125/udp \
    -p 127.0.0.1:4317:4317 \
    -p 127.0.0.1:4318:4318 \
    -v /var/run/docker.sock:/var/run/docker.sock:ro \
    -v /proc/:/host/proc/:ro \
    -v /sys/fs/cgroup/:/host/sys/fs/cgroup:ro \
    --name datadog-agent \
    gcr.io/datadoghq/agent:latest
