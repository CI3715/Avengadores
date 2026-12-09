// MisCuentasPantalla.tsx — Pantalla inicial "Mis cuentas" (Entregas 2 y 4).
// Arriba, el botón "Registrar movimiento" (se elige la cuenta en el formulario) y el banner con el patrimonio
// consolidado de hoy y el botón para ir a Patrimonio.
// Debajo, a la izquierda la tarjeta "Tus cuentas" (filtro por moneda, "Nueva cuenta" y la lista con un alto máximo)
// y a la derecha la tarjeta "Tu dinero por moneda" con los subtotales. Al final, "Actividad reciente" con los últimos movimientos
// y, a su lado, la tarjeta "Amigos conectados" que lleva a la pantalla Amigos.
// EstadoVacio si no hay cuentas o MensajeError si la carga falla. Todos los datos vienen del núcleo en Rust.
// Entrega 7: arriba de todo, si hay partes de gastos de grupo por asignar o gastos por enviar, el aviso
// "Hay movimientos compartidos por revisar" con el botón "Ver pendientes" (lleva a Sincronización).
import { useState } from "react";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import MensajeError from "../../componentes/comunes/MensajeError";
import Icono from "../../componentes/comunes/Icono";
import FiltroDesplegable from "../../componentes/comunes/FiltroDesplegable";
import ListaCuentas from "./ListaCuentas";
import FormularioNuevaCuenta from "./FormularioNuevaCuenta";
import BannerPatrimonio from "./BannerPatrimonio";
import DineroPorMoneda from "./DineroPorMoneda";
import ActividadReciente from "./ActividadReciente";
import AmigosConectados from "./AmigosConectados";
import AvisoPendientesCompartidos from "./AvisoPendientesCompartidos";
import FormularioMovimiento from "../detalle-cuenta/FormularioMovimiento";
import AvisosPresupuesto from "../presupuestos/AvisosPresupuesto";
import { useAvisarCambioLibro } from "../../hooks/useCambiosLibro";
import { useCuentas } from "../../hooks/useCuentas";
import { usePatrimonio } from "../../hooks/usePatrimonio";
import { useFechaContable } from "../../hooks/useFechaContable";
import { useActividadReciente } from "../../hooks/useActividadReciente";
import { registrarMovimiento } from "../../servicios/movimientosServicio";
import type { CrearCuentaPayload } from "../../tipos/cuenta";
import type { MovimientoDetalleDto } from "../../tipos/movimiento";
import "./misCuentas.css";

// Arma textos como "1 cuenta" o "3 cuentas" según la cantidad
function plural(cantidad: number, singular: string, plural: string) {
  return `${cantidad} ${cantidad === 1 ? singular : plural}`;
}

interface MisCuentasPantallaProps {
  onAbrirCuenta: (cuentaId: string) => void; // avisa a App qué cuenta abrir en el detalle
  onIrAPatrimonio: () => void;               // abre la pantalla "Patrimonio" desde el banner
  onIrAAmigos: () => void;                   // abre la pantalla "Amigos" desde la tarjeta "Amigos conectados"
  onIrASincronizacion: () => void;           // abre "Sincronización" desde el aviso de pendientes compartidos
}

function MisCuentasPantalla({ onAbrirCuenta, onIrAPatrimonio, onIrAAmigos, onIrASincronizacion }: MisCuentasPantallaProps) {
  const { cuentas, subtotales, cargando, error, recargar, crearCuenta } = useCuentas();
  const { fechaContable } = useFechaContable();
  // Patrimonio de hoy para el banner (lo calcula el núcleo)
  const { patrimonio, error: errorPatrimonio, recargar: recargarPatrimonio } = usePatrimonio(fechaContable);
  // Últimos movimientos de todas las cuentas (se actualizan solos cuando la lista de cuentas se recarga)
  const actividad = useActividadReciente(cuentas);
  const avisarCambioLibro = useAvisarCambioLibro();
  const [movimientoRegistrado, setMovimientoRegistrado] = useState<MovimientoDetalleDto | null>(null);

  // Moneda elegida en el filtro de la lista ("todas" muestra todas las cuentas)
  const [filtro, setFiltro] = useState("todas");
  // true mientras está abierta la ventana "Nueva cuenta"
  const [formularioAbierto, setFormularioAbierto] = useState(false);
  // true mientras está abierta la ventana "Registrar movimiento"
  const [movimientoAbierto, setMovimientoAbierto] = useState(false);

  // Opciones del filtro: "Todas las monedas" más una por cada moneda que tenga cuentas (en el orden de los subtotales)
  const opcionesFiltro = [
    { valor: "todas", etiqueta: "Todas las monedas" },
    ...subtotales.map((s) => ({ valor: s.moneda, etiqueta: s.moneda })),
  ];
  // Si la moneda filtrada ya no tiene cuentas, se vuelve a "Todas"
  const filtroElegido = opcionesFiltro.some((o) => o.valor === filtro) ? filtro : "todas";
  // Cuentas que se muestran según el filtro (solo se eligen, no se calcula nada)
  const cuentasVisibles = filtroElegido === "todas" ? cuentas : cuentas.filter((c) => c.moneda === filtroElegido);

  // Al recargar después de crear una cuenta se sigue mostrando la lista anterior, sin parpadeo.
  const cargaInicial = cargando && cuentas.length === 0;

  // Subtítulo de la cabecera, ej. "5 cuentas · 3 monedas" (no se muestra mientras carga la primera vez)
  const subtitulo = cargaInicial
    ? undefined
    : `${plural(cuentas.length, "cuenta", "cuentas")} · ${plural(subtotales.length, "moneda", "monedas")}`;

  // Crea la cuenta (el hook recarga la lista) y vuelve a pedir el patrimonio para que el banner incluya la cuenta nueva
  async function crearYActualizar(payload: CrearCuentaPayload) {
    const cuenta = await crearCuenta(payload);
    await recargarPatrimonio();
    return cuenta;
  }

  function alRegistrar(movimiento: MovimientoDetalleDto) {
    setMovimientoRegistrado(movimiento);
    avisarCambioLibro("personal");
  }

  // Botón que abre el formulario "Nueva cuenta"; se usa en la tarjeta de cuentas y en el estado vacío con distinto texto
  const botonNuevaCuenta = (texto: string) => (
    <button type="button" className="boton boton--primario" onClick={() => setFormularioAbierto(true)}>
      <Icono nombre="mas" />
      {texto}
    </button>
  );

  return (
    <>
      <CabeceraPagina titulo="Mis cuentas" subtitulo={subtitulo} />

      <div className="page-contenido">
        {movimientoRegistrado && (
          <AvisosPresupuesto
            movimiento={movimientoRegistrado}
            errorRecarga={Boolean(error || errorPatrimonio)}
            onCerrar={() => setMovimientoRegistrado(null)}
          />
        )}
        {error && <MensajeError mensaje={error.mensaje} onReintentar={recargar} />}

        {/* Partes de grupo por asignar o gastos por enviar (también se ve si todavía no hay cuentas) */}
        <AvisoPendientesCompartidos onIrASincronizacion={onIrASincronizacion} />

        {cargaInicial && <p className="mis-cuentas-cargando">Cargando cuentas…</p>}

        {/* Sin cuentas: mensaje e invitación a crear la primera */}
        {!cargando && !error && cuentas.length === 0 && (
          <section className="tarjeta">
            <EstadoVacio
              titulo="Aún no tienes cuentas"
              descripcion="Crea tu primera cuenta para empezar a llevar el control de tu dinero. Se guarda solo en este dispositivo."
              accion={botonNuevaCuenta("Crear mi primera cuenta")}
            />
          </section>
        )}

        {cuentas.length > 0 && (
          <>
            {/* Botón para anotar un gasto o ingreso en cualquier cuenta, arriba del banner a la derecha */}
            <div className="mis-cuentas-barra">
              <button type="button" className="boton boton--primario" onClick={() => setMovimientoAbierto(true)}>
                <Icono nombre="mas" />
                Registrar movimiento
              </button>
            </div>

            {/* Banner con el patrimonio consolidado de hoy */}
            <BannerPatrimonio patrimonio={patrimonio} error={errorPatrimonio} onIrAPatrimonio={onIrAPatrimonio} />

            {/* Cuentas a la izquierda y dinero por moneda a la derecha */}
            <div className="mis-cuentas-columnas">
              <section className="tarjeta panel-cuentas">
                {/* Título con la cantidad de cuentas; a la derecha el filtro por moneda y "Nueva cuenta" */}
                <header className="tarjeta-encabezado panel-cuentas-encabezado">
                  <div>
                    <h2 className="tarjeta-encabezado-titulo">
                      Tus cuentas <span className="contador">{cuentas.length}</span>
                    </h2>
                    <p className="tarjeta-encabezado-subtitulo">Toca una cuenta para ver cómo se compone su saldo.</p>
                  </div>
                  <div className="panel-cuentas-acciones">
                    {subtotales.length > 1 && (
                      <FiltroDesplegable
                        opciones={opcionesFiltro}
                        valor={filtroElegido}
                        onCambiar={setFiltro}
                        etiquetaAccesible="Filtrar cuentas por moneda"
                      />
                    )}
                    {botonNuevaCuenta("Nueva cuenta")}
                  </div>
                </header>

                {/* Lista con alto máximo: si hay muchas cuentas se desplaza dentro de la tarjeta */}
                <div className="panel-cuentas-lista">
                  <ListaCuentas cuentas={cuentasVisibles} onAbrirCuenta={onAbrirCuenta} />
                </div>
              </section>

              <DineroPorMoneda subtotales={subtotales} />
            </div>

            {/* Últimos gastos e ingresos (al tocar uno se abre su cuenta) y, al lado, la tarjeta que lleva a Amigos */}
            <div className="mis-cuentas-columnas mis-cuentas-columnas--arriba">
              <ActividadReciente
                movimientos={actividad.movimientos}
                cargando={actividad.cargando}
                error={actividad.error}
                onAbrirCuenta={onAbrirCuenta}
              />
              <AmigosConectados onIrAAmigos={onIrAAmigos} />
            </div>
          </>
        )}
      </div>

      {/* Ventana "Nueva cuenta"; al crear, se recargan la lista y el banner */}
      {formularioAbierto && (
        <FormularioNuevaCuenta onCrear={crearYActualizar} onCerrar={() => setFormularioAbierto(false)} />
      )}

      {/* Ventana "Registrar movimiento" con el campo "Cuenta" para elegir dónde se anota */}
      {movimientoAbierto && (
        <FormularioMovimiento
          cuentas={cuentas}
          onRegistrar={registrarMovimiento}
          onRegistrado={alRegistrar}
          onCerrar={() => setMovimientoAbierto(false)}
        />
      )}
    </>
  );
}

export default MisCuentasPantalla
