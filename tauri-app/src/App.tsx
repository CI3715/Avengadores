// App.tsx — Componente raíz: arma el layout (SideBar + área principal) y decide qué pantalla mostrar con estado local (sin Redux/Zustand, RES-06). La app abre directamente en "Mis cuentas" (sin login, RF-SOC-03).
// Todo va dentro de <SesionProvider>, que recuerda la sesión del servidor central (Entrega 5) para cualquier pantalla que la necesite.
import { useState } from "react";
import { SesionProvider } from "./hooks/useSesion";
import SideBar from "./componentes/layout/SideBar";
import MainPage from "./componentes/layout/MainPage";
import MisCuentasPantalla from "./pantallas/mis-cuentas/MisCuentasPantalla";
import DetalleCuentaPantalla from "./pantallas/detalle-cuenta/DetalleCuentaPantalla";
import EstadoServidorPantalla from "./pantallas/estado-servidor/EstadoServidorPantalla";
import TasasPantalla from "./pantallas/tasas/TasasPantalla";
import HistorialTasaPantalla from "./pantallas/tasas/HistorialTasaPantalla";
import PatrimonioPantalla from "./pantallas/patrimonio/PatrimonioPantalla";
import AmigosPantalla from "./pantallas/amigos/AmigosPantalla";
import VentanasSesion from "./pantallas/sesion/VentanasSesion";
import type { GrupoTasas } from "./pantallas/tasas/gruposTasa";

// Pantallas que puede mostrar la app ("tasas" es la pantalla "Monedas y tasas")
export type Pantalla =
  | "mis-cuentas"
  | "detalle-cuenta"
  | "estado-servidor"
  | "tasas"
  | "historial-tasa"
  | "patrimonio"
  | "amigos";

function App() {
  const [pantalla, setPantalla] = useState<Pantalla>("mis-cuentas");
  // id de la cuenta que se está viendo en el detalle (null si no hay ninguna abierta)
  const [cuentaAbiertaId, setCuentaAbiertaId] = useState<string | null>(null);
  // Fuente y par cuyo historial se está viendo (null si no hay ninguno abierto)
  const [grupoAbierto, setGrupoAbierto] = useState<GrupoTasas | null>(null);

  // Cambia de pantalla desde la barra lateral y cierra la cuenta o el historial abiertos
  function navegar(destino: Pantalla) {
    setCuentaAbiertaId(null);
    setGrupoAbierto(null);
    setPantalla(destino);
  }

  // Abre el historial de la fuente y par elegidos en "Monedas y tasas"
  function abrirGrupo(grupo: GrupoTasas) {
    setGrupoAbierto(grupo);
    setPantalla("historial-tasa");
  }

  // El detalle de una cuenta es parte de "Mis cuentas" y el historial de una tasa es parte de "Monedas y tasas",
  // así que en la barra lateral sigue marcado el botón de la pantalla principal
  const pantallaEnBarra: Pantalla =
    pantalla === "detalle-cuenta" ? "mis-cuentas" : pantalla === "historial-tasa" ? "tasas" : pantalla;

  // Abre el detalle de la cuenta elegida en "Mis cuentas"
  function abrirCuenta(cuentaId: string) {
    setCuentaAbiertaId(cuentaId);
    setPantalla("detalle-cuenta");
  }

  return (
    <SesionProvider>
      <div className="contenedores">
        <SideBar pantallaActiva={pantallaEnBarra} onNavegar={navegar} />

        <MainPage>
          {pantalla === "mis-cuentas" && (
            <MisCuentasPantalla
              onAbrirCuenta={abrirCuenta}
              onIrAPatrimonio={() => navegar("patrimonio")}
              onIrAAmigos={() => navegar("amigos")}
            />
          )}
          {pantalla === "detalle-cuenta" && cuentaAbiertaId && (
            <DetalleCuentaPantalla cuentaId={cuentaAbiertaId} onVolver={() => navegar("mis-cuentas")} />
          )}
          {pantalla === "estado-servidor" && <EstadoServidorPantalla />}
          {pantalla === "tasas" && <TasasPantalla onAbrirGrupo={abrirGrupo} />}
          {pantalla === "historial-tasa" && grupoAbierto && (
            <HistorialTasaPantalla
              origen={grupoAbierto.origen}
              destino={grupoAbierto.destino}
              fuente={grupoAbierto.fuente}
              onVolver={() => navegar("tasas")}
            />
          )}
          {pantalla === "patrimonio" && <PatrimonioPantalla />}
          {pantalla === "amigos" && <AmigosPantalla onIrAMisCuentas={() => navegar("mis-cuentas")} />}
        </MainPage>
      </div>

      {/* Ventanas "Iniciar sesión", "Crear cuenta" y "Mi perfil" (se abren desde el menú de usuario u otras pantallas) */}
      <VentanasSesion />
    </SesionProvider>
  );
}

export default App
