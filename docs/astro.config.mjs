import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';

const base = process.env.DOCS_BASE ?? '/';

export default defineConfig({
  site: 'https://p1mo.github.io',
  base,
  integrations: [
    starlight({
      title: 'tauri-wasm',
      description: 'Pure Rust bindings for the Tauri 2.13 webview API and plugins.',
      logo: { src: './src/assets/mark.svg', replacesTitle: false },
      favicon: '/favicon.svg',
      social: [
        { icon: 'github', label: 'GitHub', href: 'https://github.com/p1mo/tauri-wasm' },
      ],
      customCss: ['./src/styles/custom.css'],
      editLink: {
        baseUrl: 'https://github.com/p1mo/tauri-wasm/edit/main/',
      },
      lastUpdated: true,
      sidebar: [
        { label: 'Guide', autogenerate: { directory: '.' } },
      ],
    }),
  ],
});
