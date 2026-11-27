import { useRef, useState } from "react";
import Icono from "../../componentes/comunes/Icono";
import CabeceraPagina from "../../componentes/layout/CabeceraPagina";
import FormularioExportacion from "./FormularioExportacion";
import FormularioImportacion from "./FormularioImportacion";
import type { SincronizacionPersonal as EstadoPersonal } from "../../hooks/useSincronizacionPersonal";
import SincronizacionPersonal from "./SincronizacionPersonal";
import "./configuracion.css";

function ConfiguracionPantalla({ sincronizacionPersonal }: { sincronizacionPersonal: EstadoPersonal }) {
  const [modalCopia, setModalCopia] = useState<"exportar" | "importar" | null>(null);
  const botonExportar = useRef<HTMLButtonElement>(null);
  const botonImportar = useRef<HTMLButtonElement>(null);

  function cerrarModalCopia() {
    setModalCopia(null);
    const boton = modalCopia === "exportar" ? botonExportar : botonImportar;
    boton.current?.focus();
  }

  return (
    <>
      <CabeceraPagina
        titulo="Copia de seguridad"
        subtitulo="Respalda tu libro personal y mantenlo actualizado entre tus propios dispositivos."
      />

      <div className="page-contenido">
        <section className="configuracion-seccion" aria-labelledby="configuracion-copias">
          <div>
            <h2 id="configuracion-copias">Exportar e importar</h2>
            <p className="configuracion-descripcion">
              Exporta todos los eventos de tu libro o recupera una copia existente.
            </p>
          </div>

          <div className="configuracion-copias">
            <article className="tarjeta configuracion-copia">
              <header className="tarjeta-encabezado">
                <div>
                  <h3 className="tarjeta-encabezado-titulo">Exportar copia de seguridad</h3>
                  <p className="tarjeta-encabezado-subtitulo">Guarda tu libro en un archivo</p>
                </div>
                <span className="icono-suave"><Icono nombre="exportar" /></span>
              </header>
              <p>Incluye tus cuentas, movimientos, monedas y tasas. Puedes proteger la copia con una contraseña.</p>
              <button type="button" className="boton boton--primario" ref={botonExportar} onClick={() => setModalCopia("exportar")}>
                <Icono nombre="exportar" />
                Exportar copia
              </button>
            </article>

            <article className="tarjeta configuracion-copia">
              <header className="tarjeta-encabezado">
                <div>
                  <h3 className="tarjeta-encabezado-titulo">Importar copia de seguridad</h3>
                  <p className="tarjeta-encabezado-subtitulo">Recupera tu información</p>
                </div>
                <span className="icono-suave"><Icono nombre="importar" /></span>
              </header>
              <p>Agrega los eventos de una copia a tu libro actual y conserva los que ya tienes sin duplicarlos.</p>
              <button type="button" className="boton boton--primario" ref={botonImportar} onClick={() => setModalCopia("importar")}>
                <Icono nombre="importar" />
                Importar copia
              </button>
            </article>
          </div>
        </section>

        <SincronizacionPersonal sincronizacion={sincronizacionPersonal} />

        <p className="configuracion-privacidad">
          <Icono nombre="candado" tamano={14} />
          El servidor de Cuentas Claras no recibe tu libro personal.
        </p>
      </div>

      {modalCopia === "exportar" && <FormularioExportacion onCerrar={cerrarModalCopia} />}
      {modalCopia === "importar" && <FormularioImportacion onCerrar={cerrarModalCopia} />}
    </>
  );
}

export default ConfiguracionPantalla;
