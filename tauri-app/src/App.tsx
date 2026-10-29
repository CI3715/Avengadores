// App.tsx — Componente raíz: arma el layout (SideBar + área principal) y decide qué pantalla mostrar con estado local (sin Redux/Zustand, RES-06). La app abre directamente en "Mis cuentas" (sin login, RF-SOC-03).
import { useState } from "react";
import SideBar from "./componentes/layout/SideBar";
import MainPage from "./componentes/layout/MainPage";
import MisCuentasPantalla from "./pantallas/mis-cuentas/MisCuentasPantalla";
import DetalleCuentaPantalla from "./pantallas/detalle-cuenta/DetalleCuentaPantalla";
import EstadoServidorPantalla from "./pantallas/estado-servidor/EstadoServidorPantalla";
import TasasPantalla from "./pantallas/tasas/TasasPantalla";
import PatrimonioPantalla from "./pantallas/patrimonio/PatrimonioPantalla";

// Pantallas que puede mostrar la app
export type Pantalla = "mis-cuentas" | "detalle-cuenta" | "estado-servidor" | "tasas" | "patrimonio";

function App() {
  const [pantalla, setPantalla] = useState<Pantalla>("mis-cuentas");
  // id de la cuenta que se está viendo en el detalle (null si no hay ninguna abierta)
  const [cuentaAbiertaId, setCuentaAbiertaId] = useState<string | null>(null);

  // Cambia de pantalla desde la barra lateral y cierra la cuenta abierta
  function navegar(destino: Pantalla) {
    setCuentaAbiertaId(null);
    setPantalla(destino);
  }

  // Abre el detalle de la cuenta elegida en "Mis cuentas"
  function abrirCuenta(cuentaId: string) {
    setCuentaAbiertaId(cuentaId);
    setPantalla("detalle-cuenta");
  }

  return (
    <div className="contenedores">
      {/* El detalle de una cuenta es parte de "Mis cuentas", así que ese botón sigue marcado */}
      <SideBar
        pantallaActiva={pantalla === "detalle-cuenta" ? "mis-cuentas" : pantalla}
        onNavegar={navegar}
      />

      <MainPage>
        {pantalla === "mis-cuentas" && <MisCuentasPantalla onAbrirCuenta={abrirCuenta} />}
        {pantalla === "detalle-cuenta" && cuentaAbiertaId && (
          <DetalleCuentaPantalla cuentaId={cuentaAbiertaId} onVolver={() => navegar("mis-cuentas")} />
        )}
        {pantalla === "estado-servidor" && <EstadoServidorPantalla />}
        {pantalla === "tasas" && <TasasPantalla />}
        {pantalla === "patrimonio" && <PatrimonioPantalla />}
      </MainPage>
    </div>
  );
}

export default App
