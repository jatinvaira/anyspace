#!/usr/bin/env node
"use strict";

const { spawnSync } = require("child_process");
const fs = require("fs");
const path = require("path");

const binName =
  process.platform === "win32" ? "anyspace-agent.exe" : "anyspace-agent";
const binPath = path.join(__dirname, binName);

if (!fs.existsSync(binPath)) {
  console.error(
    `[anyspace] Binary not found at ${binPath}. Run "npm rebuild @jatinvaira/anyspace" or download from https://github.com/jatinvaira/anyspace/releases`,
  );
  process.exit(1);
}

const result = spawnSync(binPath, process.argv.slice(2), {
  stdio: "inherit",
});

if (result.error) {
  console.error(result.error.message);
  process.exit(1);
}
process.exit(result.status ?? 0);
