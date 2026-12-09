// PatrimonioPantalla.tsx — Pantalla "Patrimonio" (Entrega 4, RF-INF-01, RF-CAM-02, RF-CAM-04): todo el dinero en una sola moneda.
// Arriba, una tarjeta blanca para elegir la moneda base y la fecha de consulta. Si el núcleo pudo consolidar, se muestra el total;
// si falta alguna tasa, NO se muestra total: aparece un aviso que nombra el par que falta (regla de oro, INV-02).
// Debajo, lado a lado, "Composición por moneda" (subtotales) y "Tasas utilizadas"; al final, la tabla "Detalle por cuenta".
// La interfaz no convierte ni suma nada: todo lo calcula el núcleo.
import { useState } from "react";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import MensajeError from "../../componentes/comunes/MensajeError";
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import Icono from "../../componentes/comunes/Icono";
import { ComposicionPatrimonio, GraficasPatrimonio } from "./GraficasPatrimonio";
import TablaPatrimonio from "./TablaPatrimonio";
import TasasUtilizadas from "./TasasUtilizadas";
import FormularioTasa from "../tasas/FormularioTasa";
import { usePatrimonio } from "../../hooks/usePatrimonio";
import { useFechaContable } from "../../hooks/useFechaContable";
import { useMonedaBase } from "../../hooks/useMonedaBase";
import { useMonedas } from "../../hooks/useMonedas";
import { useCuentas } from "../../hooks/useCuentas";
import { useTasas } from "../../hooks/useTasas";
import { formatearFecha } from "../../utilidades/fechas";
import type { TipoCuenta } from "../../tipos/cuenta";
import type { ErrorApp } from "../../tipos/errores";
import "../mis-cuentas/misCuentas.css";
import "./patrimonio.css";

function PatrimonioPantalla() {
  const { fechaContable } = useFechaContable();
  // Fecha de consulta: si el usuario no eligió otra, sigue la fecha contable de hoy (actualizable si cambia el día)
  const [fechaEditada, setFechaEditada] = useState<string | null>(null);
  const fecha = fechaEditada ?? fechaContable;
  const { patrimonio, cargando, error, recargar } = usePatrimonio(fecha);
  const { monedaBase, cambiarMonedaBase } = useMonedaBase();
  const { monedas } = useMonedas();
  const { cuentas } = useCuentas();       // solo para el tipo de cada cuenta (ícono), mientras el núcleo no lo envíe aquí
  const { registrarTasa } = useTasas();   // para registrar la tasa que falta sin salir de la pantalla

  const [errorBase, setErrorBase] = useState<string | null>(null); // si el núcleo rechaza el cambio de moneda base
  const [registrandoTasa, setRegistrandoTasa] = useState(false);   // ventana "Registrar tasa de cambio" abierta

  // La moneda base que se muestra: la del hook, o la que vino en el patrimonio mientras carga
  const base = monedaBase ?? patrimonio?.moneda_base ?? "";

  // Tipo de cada cuenta por id (para el ícono y "Efectivo · VES" en la tabla)
  const tipoPorCuenta: Record<string, TipoCuenta> = Object.fromEntries(cuentas.map((c) => [c.id, c.tipo]));

  // Cambia la moneda base y vuelve a pedir el patrimonio. Ningún saldo cambia, solo la moneda del total (RF-CAM-02)
  async function alCambiarBase(codigo: string) {
    setErrorBase(null);
    try {
      await cambiarMonedaBase(codigo);
    } catch (e) {
      setErrorBase((e as ErrorApp).mensaje);
    }
  }

  const tasasUsadas = patrimonio?.tasas_utilizadas ?? [];
  const hayTotal = patrimonio?.total_consolidado_formateado != null;
  const hayCuentas = patrimonio !== null && patrimonio.cuentas.length > 0;
  // Par que falta, si el núcleo lo envía separado (propuesta); si no, el formulario abre con la base como destino
  const faltante = patrimonio?.tasas_faltantes?.[0];

  return (
    <>
      <CabeceraPagina titulo="Patrimonio" subtitulo="Todo tu dinero en una sola moneda" />

      <div className="page-contenido">
        {/* Filtros en una tarjeta blanca: moneda base, fecha de consulta y una ayuda a la derecha */}
        <section className="tarjeta patrimonio-filtros">
          <CampoFormulario etiqueta="Moneda base" htmlFor="patrimonio-base">
            <select id="patrimonio-base" value={base} onChange={(e) => alCambiarBase(e.target.value)}>
              {monedas.map((m) => (
                <option key={m.codigo} value={m.codigo}>
                  {m.codigo} · {m.nombre}
                </option>
              ))}
            </select>
          </CampoFormulario>

          <CampoFormulario etiqueta="Consultar al" htmlFor="patrimonio-fecha">
            <input id="patrimonio-fecha" type="date" value={fecha} onChange={(e) => setFechaEditada(e.target.value || null)} />
          </CampoFormulario>

          <p className="patrimonio-filtros-ayuda">
            <Icono nombre="info" tamano={15} />
            Se aplican saldos y tasas de esa fecha
          </p>
        </section>

        {errorBase && <MensajeError mensaje={errorBase} />}
        {error && <MensajeError mensaje={error.mensaje} onReintentar={recargar} />}
        {cargando && !patrimonio && <p className="patrimonio-cargando">Calculando patrimonio…</p>}

        {/* Sin cuentas no hay nada que consolidar */}
        {patrimonio && patrimonio.cuentas.length === 0 && (
          <section className="tarjeta">
            <EstadoVacio
              titulo="Aún no tienes cuentas"
              descripcion="Crea una cuenta en «Mis cuentas» para ver aquí tu patrimonio."
            />
          </section>
        )}

        {/* Total consolidado: solo si el núcleo pudo convertir todas las monedas */}
        {hayCuentas && hayTotal && (
          <section className="patrimonio-total">
            <p className="patrimonio-total-etiqueta">Total consolidado en {patrimonio.moneda_base}</p>
            <p className="patrimonio-total-monto monto">{patrimonio.total_consolidado_formateado}</p>
            <p className="patrimonio-total-detalle">
              {tasasUsadas.length === 0
                ? `Sin conversiones: todo está en ${patrimonio.moneda_base}`
                : `Calculado con ${tasasUsadas.length} ${tasasUsadas.length === 1 ? "tasa" : "tasas"}`}
              {" · al "}
              {formatearFecha(patrimonio.fecha_consulta)}
            </p>
          </section>
        )}

        {/* Falta una tasa: aviso en lugar del total (nunca se inventa una conversión) */}
        {hayCuentas && !hayTotal && (
          <section className="patrimonio-aviso" role="alert">
            <span className="patrimonio-aviso-icono">
              <Icono nombre="alerta" tamano={22} />
            </span>
            <div className="patrimonio-aviso-texto">
              <p className="patrimonio-aviso-titulo">No se puede mostrar el total en {patrimonio.moneda_base}</p>
              {patrimonio.tasa_faltante_aviso && <p>{patrimonio.tasa_faltante_aviso}.</p>}
              <p className="patrimonio-aviso-nota">
                Mientras tanto, te mostramos cada moneda por separado. Nunca inventamos una conversión.
              </p>
            </div>
            <button type="button" className="boton patrimonio-aviso-boton" onClick={() => setRegistrandoTasa(true)}>
              <Icono nombre="mas" />
              Registrar tasa
            </button>
          </section>
        )}

        {hayCuentas && (
          <div className="patrimonio-resumen">
            <ComposicionPatrimonio
              cuentas={patrimonio.cuentas}
              monedaBase={patrimonio.moneda_base}
              subtotales={patrimonio.subtotales}
              monedas={monedas}
            />
            <TasasUtilizadas tasas={tasasUsadas} hayTasasFaltantes={Boolean(patrimonio.tasa_faltante_aviso)} />
          </div>
        )}

        {/* Detalle por cuenta */}
        {hayCuentas && (
          <section className="tarjeta patrimonio-detalle">
            <header className="tarjeta-encabezado patrimonio-detalle-encabezado">
              <div>
                <h2 className="tarjeta-encabezado-titulo">Detalle por cuenta</h2>
                <p className="tarjeta-encabezado-subtitulo">
                  El saldo de cada cuenta a la fecha, en su moneda y en {patrimonio.moneda_base}.
                </p>
              </div>
            </header>
            <TablaPatrimonio cuentas={patrimonio.cuentas} monedaBase={patrimonio.moneda_base} tipoPorCuenta={tipoPorCuenta} />
          </section>
        )}
        <GraficasPatrimonio />
      </div>

      {/* "Registrar tasa" desde el aviso: abre con la moneda base como destino (y el origen, si el núcleo lo envía) */}
      {registrandoTasa && (
        <FormularioTasa
          origenInicial={faltante?.moneda_origen}
          destinoInicial={faltante?.moneda_destino ?? base}
          onRegistrar={registrarTasa}
          onCerrar={() => setRegistrandoTasa(false)}
        />
      )}
    </>
  );
}

export default PatrimonioPantalla
