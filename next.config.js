/** @type {import('next').NextConfig} */
const isProd = process.env.NODE_ENV === "production";

module.exports = {
  // Static export for Tauri (no Node server in the bundle)
  output: "export",
  images: { unoptimized: true },
  // Tauri serves files relative; ensure trailing slashes match
  trailingSlash: true,
  // Suppress Next telemetry noise
  experimental: {},
};
