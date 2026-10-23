// DetalleCuentaPantalla.tsx — Pantalla de detalle de una cuenta (Entrega 3): botón para volver, nombre, "Tipo · Moneda", saldo actual y lista de movimientos.
// En los siguientes pasos se agregan los formularios para registrar y corregir.
// Los datos vienen del núcleo con useDetalleCuenta; aquí no se calcula ningún monto.
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import MensajeError from "../../componentes/comunes/MensajeError";
import Icono from "../../componentes/comunes/Icono";
import ListaMovimientos from "./ListaMovimientos";
import { etiquetaTipoCuenta } from "../mis-cuentas/tiposCuenta";
import { useDetalleCuenta } from "../../hooks/useDetalleCuenta";
import "./detalleCuenta.css";

interface DetalleCuentaPantallaProps {
  cuentaId: string;      // cuenta que se eligió en "Mis cuentas"
  onVolver: () => void;  // regresa a la lista de cuentas
}

function DetalleCuentaPantalla({ cuentaId, onVolver }: DetalleCuentaPantallaProps) {
  const { detalle, cargando, error, recargar } = useDetalleCuenta(cuentaId);

  // Mientras llega el detalle se muestra un título genérico
  const titulo = detalle?.nombre ?? "Cuenta";
  const subtitulo = detalle ? `${etiquetaTipoCuenta(detalle.tipo)} · ${detalle.moneda}` : undefined;

  return (
    <>
      <CabeceraPagina titulo={titulo} subtitulo={subtitulo} />

      <div className="page-contenido">
        {/* Botón para regresar a la lista de cuentas */}
        <div>
          <button type="button" className="boton-volver" onClick={onVolver}>
            <Icono nombre="volver" />
            Mis cuentas
          </button>
        </div>

        {error && <MensajeError mensaje={error.mensaje} onReintentar={recargar} />}

        {/* Solo en la primera carga; al recargar se sigue viendo el detalle anterior */}
        {!detalle && cargando && <p className="detalle-cargando">Cargando cuenta…</p>}

        {detalle && (
          // Saldo actual tal como lo calcula el núcleo (saldo inicial + ingresos − gastos ± ajustes)
          <section className="tarjeta saldo-cuenta">
            <p className="saldo-cuenta-etiqueta">Saldo actual</p>
            <p className="saldo-cuenta-monto monto">{detalle.saldo_actual_formateado}</p>
          </section>
        )}

        {detalle && (
          // Historial de movimientos de la cuenta
          <section className="tarjeta panel-movimientos">
            <h2 className="panel-movimientos-titulo">Movimientos</h2>
            <ListaMovimientos movimientos={detalle.movimientos} />
          </section>
        )}
      </div>
    </>
  );
}

export default DetalleCuentaPantalla
