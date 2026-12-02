import { fileURLToPath, URL } from 'node:url'

import { defineConfig, type Plugin } from 'vite'
import vue from '@vitejs/plugin-vue'
import vueJsx from '@vitejs/plugin-vue-jsx'
import tailwindcss from '@tailwindcss/vite'
import vueDevTools from 'vite-plugin-vue-devtools'
import Components from 'unplugin-vue-components/vite';
import {PrimeVueResolver} from '@primevue/auto-import-resolver';

function primeIconsOptimize(): Plugin {
  return {
    name: 'primeicons-optimize',
    transform(code, id) {
      if (id.includes('primeicons') && id.endsWith('.css')) {
        return code.replace(/font-display:\s*block/g, 'font-display: swap');
      }
      return null;
    },
    transformIndexHtml(_html, ctx) {
      if (!ctx.bundle) return [];
      const woff2 = Object.keys(ctx.bundle).find(
        (file) => file.includes('primeicons') && file.endsWith('.woff2'),
      );
      if (!woff2) return [];
      return [
        {
          tag: 'link',
          attrs: {
            rel: 'preload',
            as: 'font',
            type: 'font/woff2',
            href: `/${woff2}`,
            crossorigin: '',
          },
          injectTo: 'head',
        },
      ];
    },
  };
}

// https://vite.dev/config/
export default defineConfig({
  plugins: [
    primeIconsOptimize(),
    tailwindcss(),
    vue(),
    vueJsx(),
    vueDevTools(),
    Components({
      resolvers: [
        PrimeVueResolver()
      ]
    })
  ],
  build: {
    rolldownOptions: {
      output: {
        codeSplitting: {
          groups: [
            { name: 'vue-vendor', test: /node_modules[\\/](vue|vue-router|pinia)[\\/]/ },
            { name: 'primevue', test: /node_modules[\\/](primevue|@primeuix|@primevue)[\\/]/ },
            { name: 'markdown', test: /node_modules[\\/](marked|dompurify)[\\/]/ },
          ],
        },
      },
    },
  },
  server: {
    proxy: {
      // Any request starting with /api will be forwarded to your Rust backend
      '/api': {
        target: 'http://127.0.0.1:6969',
        changeOrigin: true,
        // (Optional) secure: false if you are using https locally with self-signed certs
      }
    }
  },
  preview: {
    proxy: {
      '/api': {
        target: 'http://127.0.0.1:6969',
        changeOrigin: true,
      }
    }
  },
  resolve: {
    alias: {
      // Use a more robust path resolution for Windows
      '@': fileURLToPath(new URL('./src', import.meta.url))
    }
  },
  // This helps Vite 8 ignore the dependency scanning logic that's crashing
  optimizeDeps: {
    entries: ['./index.html']
  }
})
