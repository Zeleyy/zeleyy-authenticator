import { defineConfig, type UserConfig } from "vite";
import react from "@vitejs/plugin-react";
import path from "path";
import { globSync } from "glob";
import { readFileSync, writeFileSync } from "fs";
import { ViteMinifyPlugin } from "vite-plugin-minify";

const host = process.env.TAURI_DEV_HOST;

export default defineConfig((): UserConfig => ({
    plugins: [
        react({ compiler: true }),
        ViteMinifyPlugin({}),
        {
            name: "minify-locales-json",
            apply: "build",
            closeBundle() {
                const localesDir = path.resolve(import.meta.dirname, "dist/locales");
                const files = globSync(`${localesDir}/**/*.json`);

                files.forEach((filePath) => {
                    try {
                        const content = readFileSync(filePath, "utf-8");
                        const minified = JSON.stringify(JSON.parse(content));
                        writeFileSync(filePath, minified);
                    } catch (err) {
                        console.error(`Error minifying ${filePath}:`, err);
                    }
                });
            },
        },
    ],

    build: {
        target: "esnext",
        cssMinify: "lightningcss",
        cssCodeSplit: false,
        chunkSizeWarningLimit: 1000,
        sourcemap: false,

        rolldownOptions: {
            treeshake: {
                moduleSideEffects: (id) => /\.(css|scss|sass)$/.test(id),
            },
            output: {
                strictExecutionOrder: true,
                codeSplitting: {
                    minSize: 15000,
                    groups: [
                        {
                            name: "vendor-react",
                            test: /node_modules[\\/](react|react-dom|scheduler)[\\/]/,
                            priority: 60,
                        },
                        {
                            name: "vendor-router",
                            test: /node_modules[\\/](react-router|@remix-run)[\\/]/,
                            priority: 50,
                        },
                        {
                            name: "vendor-motion",
                            test: /node_modules[\\/](motion|framer-motion)[\\/]/,
                            priority: 45,
                        },
                        {
                            name: "vendor-data",
                            test: /node_modules[\\/](@tanstack[\\/]react-query|zustand)[\\/]/,
                            priority: 40,
                        },
                        {
                            name: "vendor-qr",
                            test: /node_modules[\\/]html5-qrcode[\\/]/,
                            priority: 35,
                        },
                        {
                            name: "vendor-tauri",
                            test: /node_modules[\\/]@tauri-apps[\\/]/,
                            priority: 30,
                        },
                        {
                            name: "vendor-i18n",
                            test: /node_modules[\\/](i18next|react-i18next|i18next-resources-to-backend)[\\/]/,
                            priority: 20,
                        },
                        {
                            name: "vendor-icons",
                            test: /node_modules[\\/](lucide)[\\/]/,
                            priority: 10,
                        },
                        {
                            name: "vendor-others",
                            test: /node_modules[\\/]/,
                            priority: 5,
                        },
                    ],
                },
            },
        },
    },

    resolve: {
        alias: [{ find: "@", replacement: path.resolve(import.meta.dirname, "./src") }],
    },

    clearScreen: false,

    server: {
        port: 1420,
        strictPort: true,
        host: host || false,
        hmr: host
            ? {
                  protocol: "ws",
                  host,
                  port: 1421,
              }
            : undefined,
        watch: {
            ignored: ["**/src-tauri/**"],
        },
    },
}));
