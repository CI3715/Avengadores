// main.tsx — Punto de entrada de React: monta <App /> en #root y carga los estilos globales. No debería contener lógica adicional.
import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./estilos/variables.css";
import "./estilos/global.css";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
