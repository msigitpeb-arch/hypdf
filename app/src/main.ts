import '@fontsource/red-hat-text/latin-600.css';
import '@fontsource/radio-canada-big/latin-400.css';
import '@fontsource/radio-canada-big/latin-500.css';
import '@fontsource/radio-canada-big/latin-600.css';
import '@fontsource/spline-sans-mono/latin-500.css';
import './theme.css';
import './app.css';
import './lib/theme.svelte';
import { mount } from 'svelte';
import App from './App.svelte';

const target = document.getElementById('app');
if (!target) throw new Error('missing #app');
mount(App, { target });
