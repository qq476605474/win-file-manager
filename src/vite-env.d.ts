/// <reference types="vite/client" />

declare const __APP_VERSION__: string;
declare module 'marked' {
  export const marked: {
    parse(src: string, options?: Record<string, unknown>): string | Promise<string>;
  };
}
