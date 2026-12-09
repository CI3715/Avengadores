// App.tsx — Componente raíz: arma el layout (SideBar + área principal) y decide qué pantalla mostrar con estado local (sin Redux/Zustand, RES-06). La app abre directamente en "Mis cuentas" (sin login, RF-SOC-03).
// Todo va dentro de <SesionProvider>, que recuerda la sesión del servidor central (Entrega 5) para cualquier pantalla que la necesite,
// y de <SincronizacionProvider>, que trae al libro las partes de los gastos de grupo y envía la cola sin conexión (Entrega 7).
import { useState } from "react";
import { SesionProvider } from "./hooks/useSesion";
import { SincronizacionProvider } from "./hooks/useSincronizacion";
import { CambiosLibroProvider } from "./hooks/useCambiosLibro";
import { useSincronizacionPersonal } from "./hooks/useSincronizacionPersonal";
import { usePantallaCompleta } from "./hooks/usePantallaCompleta";
import SideBar from "./componentes/layout/SideBar";
import MainPage from "./componentes/layout/MainPage";
import MisCuentasPantalla from "./pantallas/mis-cuentas/MisCuentasPantalla";
import DetalleCuentaPantalla from "./pantallas/detalle-cuenta/DetalleCuentaPantalla";
import EstadoServidorPantalla from "./pantallas/estado-servidor/EstadoServidorPantalla";
import TasasPantalla from "./pantallas/tasas/TasasPantalla";
import CategoriasPantalla from "./pantallas/categorias/CategoriasPantalla";
import PresupuestosPantalla from "./pantallas/presupuestos/PresupuestosPantalla";
import EvolucionMensualPantalla from "./pantallas/informes/EvolucionMensualPantalla";
import GastoPorCategoriaPantalla from "./pantallas/informes/GastoPorCategoriaPantalla";
import HistorialTasaPantalla from "./pantallas/tasas/HistorialTasaPantalla";
import PatrimonioPantalla from "./pantallas/patrimonio/PatrimonioPantalla";
import AmigosPantalla from "./pantallas/amigos/AmigosPantalla";
import GruposPantalla from "./pantallas/grupos/GruposPantalla";
import DetalleGrupoPantalla from "./pantallas/grupos/DetalleGrupoPantalla";
import SincronizacionPantalla from "./pantallas/sincronizacion/SincronizacionPantalla";
import ConfiguracionPantalla from "./pantallas/configuracion/ConfiguracionPantalla";
import VentanasSesion from "./pantallas/sesion/VentanasSesion";
import type { GrupoTasas } from "./pantallas/tasas/gruposTasa";

// Pantallas que puede mostrar la app ("tasas" es la pantalla "Monedas y tasas")
export type Pantalla =
  | "mis-cuentas"
  | "detalle-cuenta"
  | "estado-servidor"
  | "tasas"
  | "categorias"
  | "presupuestos"
  | "gasto-por-categoria"
  | "evolucion-mensual"
  | "historial-tasa"
  | "patrimonio"
  | "amigos"
  | "grupos"
  | "detalle-grupo"
  | "sincronizacion"
  | "configuracion";

function ContenidoApp() {
  // F11 alterna la pantalla completa; Escape sale de ella (si no hay una ventana emergente abierta)
  usePantallaCompleta();

  const [pantalla, setPantalla] = useState<Pantalla>("mis-cuentas");
  const sincronizacionPersonal = useSincronizacionPersonal();
  // id de la cuenta que se está viendo en el detalle (null si no hay ninguna abierta)
  const [cuentaAbiertaId, setCuentaAbiertaId] = useState<string | null>(null);
  // Fuente y par cuyo historial se está viendo (null si no hay ninguno abierto)
  const [grupoAbierto, setGrupoAbierto] = useState<GrupoTasas | null>(null);
  // id del grupo compartido que se está viendo (null si no hay ninguno abierto)
  const [grupoCompartidoId, setGrupoCompartidoId] = useState<string | null>(null);

  // Cambia de pantalla desde la barra lateral y cierra la cuenta, el historial o el grupo abiertos
  function navegar(destino: Pantalla) {
    setCuentaAbiertaId(null);
    setGrupoAbierto(null);
    setGrupoCompartidoId(null);
    setPantalla(destino);
  }

  // Abre el detalle de un grupo compartido (miembros, gastos y balances)
  function abrirGrupoCompartido(grupoId: string) {
    setGrupoCompartidoId(grupoId);
    setPantalla("detalle-grupo");
  }

  // Abre el historial de la fuente y par elegidos en "Monedas y tasas"
  function abrirGrupo(grupo: GrupoTasas) {
    setGrupoAbierto(grupo);
    setPantalla("historial-tasa");
  }

  // El detalle de una cuenta es parte de "Mis cuentas", el historial de una tasa es parte de "Monedas y tasas"
  // y el detalle de un grupo es parte de "Grupos": en la barra lateral sigue marcado el botón de la pantalla principal
  const pantallaEnBarra: Pantalla =
    pantalla === "detalle-cuenta"
      ? "mis-cuentas"
      : pantalla === "historial-tasa"
        ? "tasas"
        : pantalla === "detalle-grupo"
          ? "grupos"
          : pantalla;

  // Abre el detalle de la cuenta elegida en "Mis cuentas"
  function abrirCuenta(cuentaId: string) {
    setCuentaAbiertaId(cuentaId);
    setPantalla("detalle-cuenta");
  }

  return (
    <SesionProvider>
      <SincronizacionProvider>
        <div className="contenedores">
          <SideBar pantallaActiva={pantallaEnBarra} onNavegar={navegar} />

          <MainPage>
            {pantalla === "mis-cuentas" && (
              <MisCuentasPantalla
                onAbrirCuenta={abrirCuenta}
                onIrAPatrimonio={() => navegar("patrimonio")}
                onIrAAmigos={() => navegar("amigos")}
                onIrASincronizacion={() => navegar("sincronizacion")}
              />
            )}
            {pantalla === "detalle-cuenta" && cuentaAbiertaId && (
              <DetalleCuentaPantalla
                cuentaId={cuentaAbiertaId}
                onVolver={() => navegar("mis-cuentas")}
                onAbrirGrupo={abrirGrupoCompartido}
              />
            )}
            {pantalla === "estado-servidor" && <EstadoServidorPantalla />}
            {pantalla === "tasas" && <TasasPantalla onAbrirGrupo={abrirGrupo} />}
            {pantalla === "categorias" && <CategoriasPantalla />}
            {pantalla === "presupuestos" && <PresupuestosPantalla />}
            {pantalla === "gasto-por-categoria" && <GastoPorCategoriaPantalla />}
            {pantalla === "evolucion-mensual" && <EvolucionMensualPantalla />}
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
            {pantalla === "grupos" && (
              <GruposPantalla onAbrirGrupo={abrirGrupoCompartido} onIrAMisCuentas={() => navegar("mis-cuentas")} />
            )}
            {pantalla === "detalle-grupo" && grupoCompartidoId && (
              <DetalleGrupoPantalla
                key={grupoCompartidoId}
                grupoId={grupoCompartidoId}
                onVolver={() => navegar("grupos")}
                onIrAMisCuentas={() => navegar("mis-cuentas")}
                onIrASincronizacion={() => navegar("sincronizacion")}
              />
            )}
            {pantalla === "sincronizacion" && (
              <SincronizacionPantalla
                onAbrirGrupo={abrirGrupoCompartido}
                onIrAMisCuentas={() => navegar("mis-cuentas")}
              />
            )}
            {pantalla === "configuracion" && <ConfiguracionPantalla sincronizacionPersonal={sincronizacionPersonal} />}
          </MainPage>
        </div>

        {/* Ventanas "Iniciar sesión", "Crear cuenta" y "Mi perfil" (se abren desde el menú de usuario u otras pantallas) */}
        <VentanasSesion />
      </SincronizacionProvider>
    </SesionProvider>
  );
}

export default function App() {
  return (
    <CambiosLibroProvider>
      <ContenidoApp />
    </CambiosLibroProvider>
  );
}
