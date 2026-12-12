import './app.css';
import { mount } from 'svelte';
import App from './App.svelte';
import { railPosition } from '$lib/rail.svelte';
import { applyStoredTheme } from '$lib/theme.svelte';

// Apply the last theme and rail position before mounting so start-up does not flash the defaults.
applyStoredTheme();
railPosition.restore();

mount(App, { target: document.getElementById('app')! });
