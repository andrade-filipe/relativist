import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import starlightLinksValidator from 'starlight-links-validator';
import starlightLlmsTxt from 'starlight-llms-txt';
import { BASE } from './scripts/sync-kb.mjs';

export default defineConfig({
  site: 'https://andrade-filipe.github.io',
  base: BASE,
  integrations: [
    starlight({
      title: 'Relativist',
      plugins: [starlightLinksValidator(), starlightLlmsTxt()],
    }),
  ],
});
