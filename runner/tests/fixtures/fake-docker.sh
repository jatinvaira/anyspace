#!/usr/bin/env bash
joined="$*"
if [[ "$joined" == *"compose"* && "$joined" == *"ps"* ]]; then
  echo '{"State":"running"}'
  exit 0
fi
if [[ "$joined" == *"compose"* && "$joined" == *"up"* ]]; then
  exit 0
fi
if [[ "$joined" == *"compose"* && "$joined" == *"stop"* ]]; then
  exit 0
fi
exit 0
