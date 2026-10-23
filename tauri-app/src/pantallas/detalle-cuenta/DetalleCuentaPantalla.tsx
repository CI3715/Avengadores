// DetalleCuentaPantalla.tsx — Pantalla de detalle de una cuenta (Entrega 3): botón para volver, nombre, "Tipo · Moneda", saldo actual,
// botón "Registrar movimiento" y lista de movimientos. En el siguiente paso se agrega el formulario para corregir.
// Los datos vienen del núcleo con useDetalleCuenta; aquí no se calcula ningún monto.
import { useState } from "react";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import MensajeError from "../../componentes/comunes/MensajeError";
import Icono from "../../componentes/comunes/Icono";
import ListaMovimientos from "./ListaMovimientos";
import FormularioMovimiento from "./FormularioMovimiento";
import { etiquetaTipoCuenta } from "../mis-cuentas/tiposCuenta";
import { useDetalleCuenta } from "../../hooks/useDetalleCuenta";
import "./detalleCuenta.css";

interface DetalleCuentaPantallaProps {
  cuentaId: string;      // cuenta que se eligió en "Mis cuentas"
  onVolver: () => void;  // regresa a la lista de cuentas
}

function DetalleCuentaPantalla({ cuentaId, onVolver }: DetalleCuentaPantallaProps) {
  const { detalle, cargando, error, recargar, registrarMovimiento } = useDetalleCuenta(cuentaId);
  // true mientras está abierta la ventana "Registrar movimiento"
  const [formularioAbierto, setFormularioAbierto] = useState(false);

  // Mientras llega el detalle se muestra un título genérico
  const titulo = detalle?.nombre ?? "Cuenta";
  const subtitulo = detalle ? `${etiquetaTipoCuenta(detalle.tipo)} · ${detalle.moneda}` : undefined;

  return (
    <>
      <CabeceraPagina titulo={titulo} subtitulo={subtitulo} />

      <div className="page-contenido">
        {/* Barra superior: volver a la izquierda, registrar movimiento a la derecha */}
        <div className="detalle-barra">
          <button type="button" className="boton-volver" onClick={onVolver}>
            <Icono nombre="volver" />
            Mis cuentas
          </button>

          {detalle && (
            <button type="button" className="boton boton--primario" onClick={() => setFormularioAbierto(true)}>
              <Icono nombre="mas" />
              Registrar movimiento
            </button>
          )}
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

      {/* Ventana para anotar un gasto o un ingreso; al guardar, el hook recarga el detalle */}
      {formularioAbierto && detalle && (
        <FormularioMovimiento
          cuenta={detalle}
          onRegistrar={registrarMovimiento}
          onCerrar={() => setFormularioAbierto(false)}
        />
      )}
    </>
  );
}

export default DetalleCuentaPantalla
