import { createApp } from 'vue';
import './assets/base.css';
import PrimeVue from 'primevue/config';
import StyleClass from 'primevue/styleclass';
import ToastService from 'primevue/toastservice';
import 'primeicons/primeicons.css';
import { createPinia } from 'pinia';
import App from './App.vue';
import { IntelligencePreset } from '@/theme';
import { router } from '@/router';
import { useUserStore } from '@/stores/user';

const pinia = createPinia();
const app = createApp(App);

app.use(PrimeVue, {
  theme: {
    preset: IntelligencePreset,
    options: {
      darkModeSelector: true,
    },
  },
});
app.use(ToastService);
app.use(pinia);
app.directive('styleclass', StyleClass);
app.use(router);

useUserStore().init();

app.mount('#app');
