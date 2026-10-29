// App.tsx — Componente raíz: arma el layout (SideBar + área principal) y decide qué pantalla mostrar con estado local (sin Redux/Zustand, RES-06). La app abre directamente en "Mis cuentas" (sin login, RF-SOC-03).
import { useState } from "react";
import SideBar from "./componentes/layout/SideBar";
import MainPage from "./componentes/layout/MainPage";
import MisCuentasPantalla from "./pantallas/mis-cuentas/MisCuentasPantalla";
import DetalleCuentaPantalla from "./pantallas/detalle-cuenta/DetalleCuentaPantalla";
import EstadoServidorPantalla from "./pantallas/estado-servidor/EstadoServidorPantalla";
import TasasPantalla from "./pantallas/tasas/TasasPantalla";
import HistorialTasaPantalla from "./pantallas/tasas/HistorialTasaPantalla";
import PatrimonioPantalla from "./pantallas/patrimonio/PatrimonioPantalla";

// Pantallas que puede mostrar la app
export type Pantalla =
  | "mis-cuentas"
  | "detalle-cuenta"
  | "estado-servidor"
  | "tasas"
  | "historial-tasa"
  | "patrimonio";

function App() {
  const [pantalla, setPantalla] = useState<Pantalla>("mis-cuentas");
  // id de la cuenta que se está viendo en el detalle (null si no hay ninguna abierta)
  const [cuentaAbiertaId, setCuentaAbiertaId] = useState<string | null>(null);
  // Par de monedas cuyo historial se está viendo (null si no hay ninguno abierto)
  const [parAbierto, setParAbierto] = useState<{ origen: string; destino: string } | null>(null);

  // Cambia de pantalla desde la barra lateral y cierra la cuenta o el par abiertos
  function navegar(destino: Pantalla) {
    setCuentaAbiertaId(null);
    setParAbierto(null);
    setPantalla(destino);
  }

  // Abre el historial del par elegido en "Tasas de cambio"
  function abrirPar(origen: string, destino: string) {
    setParAbierto({ origen, destino });
    setPantalla("historial-tasa");
  }

  // El detalle de una cuenta es parte de "Mis cuentas" y el historial de un par es parte de "Tasas de cambio",
  // así que en la barra lateral sigue marcado el botón de la pantalla principal
  const pantallaEnBarra: Pantalla =
    pantalla === "detalle-cuenta" ? "mis-cuentas" : pantalla === "historial-tasa" ? "tasas" : pantalla;

  // Abre el detalle de la cuenta elegida en "Mis cuentas"
  function abrirCuenta(cuentaId: string) {
    setCuentaAbiertaId(cuentaId);
    setPantalla("detalle-cuenta");
  }

  return (
    <div className="contenedores">
      <SideBar pantallaActiva={pantallaEnBarra} onNavegar={navegar} />

      <MainPage>
        {pantalla === "mis-cuentas" && <MisCuentasPantalla onAbrirCuenta={abrirCuenta} />}
        {pantalla === "detalle-cuenta" && cuentaAbiertaId && (
          <DetalleCuentaPantalla cuentaId={cuentaAbiertaId} onVolver={() => navegar("mis-cuentas")} />
        )}
        {pantalla === "estado-servidor" && <EstadoServidorPantalla />}
        {pantalla === "tasas" && <TasasPantalla onAbrirPar={abrirPar} />}
        {pantalla === "historial-tasa" && parAbierto && (
          <HistorialTasaPantalla
            origen={parAbierto.origen}
            destino={parAbierto.destino}
            onVolver={() => navegar("tasas")}
          />
        )}
        {pantalla === "patrimonio" && <PatrimonioPantalla />}
      </MainPage>
    </div>
  );
}

export default App
