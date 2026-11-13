// main.tsx — Punto de entrada de React: monta <App /> en #root y carga los estilos globales. No debería contener lógica adicional.
import React from "react";
import ReactDOM from "react-dom/client";
// Letra Inter guardada dentro de la app (no la descarga de internet)
import "@fontsource-variable/inter";
// Primero las variables (colores, fuentes) y después los estilos base que las usan
import "./estilos/variables.css";
import "./estilos/global.css";
// App va después de los estilos generales: así los estilos de cada pantalla pueden ajustar los generales (y no al revés)
import App from "./App";

// Busca el <div id="root"> de index.html y dibuja la app dentro.
// StrictMode solo actúa en desarrollo: ayuda a detectar errores comunes de React.
ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
