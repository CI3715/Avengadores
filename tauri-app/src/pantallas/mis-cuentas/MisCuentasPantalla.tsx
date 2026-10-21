// MisCuentasPantalla.tsx — Pantalla inicial "Mis cuentas" (Entrega 2): usa useCuentas y muestra ListaCuentas con SubtotalesMoneda, EstadoVacio si no hay cuentas o MensajeError si la carga falla. Los datos vienen del núcleo en Rust.
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import EstadoVacio from "../../componentes/comunes/EstadoVacio";
import MensajeError from "../../componentes/comunes/MensajeError";
import ListaCuentas from "./ListaCuentas";
import SubtotalesMoneda from "./SubtotalesMoneda";
import { useCuentas } from "../../hooks/useCuentas";
import "./misCuentas.css";

function plural(cantidad: number, singular: string, plural: string) {
  return `${cantidad} ${cantidad === 1 ? singular : plural}`;
}

function MisCuentasPantalla() {
  const { cuentas, subtotales, cargando, error, recargar } = useCuentas();

  // Al recargar después de crear una cuenta se sigue mostrando la lista anterior, sin parpadeo.
  const cargaInicial = cargando && cuentas.length === 0;

  const subtitulo = cargaInicial
    ? undefined
    : `${plural(cuentas.length, "cuenta", "cuentas")} · ${plural(subtotales.length, "moneda", "monedas")}`;

  return (
    <>
      <CabeceraPagina titulo="Mis cuentas" subtitulo={subtitulo} />

      <div className="page-contenido">
        {error && <MensajeError mensaje={error.mensaje} onReintentar={recargar} />}

        {cargaInicial && <p className="mis-cuentas-cargando">Cargando cuentas…</p>}

        {!cargando && !error && cuentas.length === 0 && (
          <section className="tarjeta">
            <EstadoVacio
              titulo="Aún no tienes cuentas"
              descripcion="Crea tu primera cuenta para empezar a llevar el control de tu dinero. Se guarda solo en este dispositivo."
            />
          </section>
        )}

        {cuentas.length > 0 && (
          <section className="tarjeta panel-cuentas">
            <ListaCuentas cuentas={cuentas} />
            <SubtotalesMoneda subtotales={subtotales} />
          </section>
        )}
      </div>
    </>
  );
}

export default MisCuentasPantalla
