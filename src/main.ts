import './app.css';
import { mount } from 'svelte';
import App from './App.svelte';
import { applyStoredTheme } from '$lib/theme.svelte';

// Paint the last theme before mounting so start-up does not flash the default theme.
applyStoredTheme();

mount(App, { target: document.getElementById('app')! });
