import { useState, type FormEvent } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import Icono from "../../componentes/comunes/Icono";
import MensajeError from "../../componentes/comunes/MensajeError";
import Modal from "../../componentes/comunes/Modal";
import { useAvisarCambioLibro } from "../../hooks/useCambiosLibro";
import { importarCopiaSeguridad, inspeccionarCopiaSeguridad } from "../../servicios/copiasSeguridadServicio";
import type { ResumenImportacionDto } from "../../tipos/copiaSeguridad";
import type { ErrorApp } from "../../tipos/errores";
import SelectorRuta from "./SelectorRuta";

const ID_FORMULARIO = "formulario-importacion";
const ERROR_FRASE_BACKEND = "Frase de paso incorrecta o archivo dañado";

interface ArchivoSeleccionado {
  ruta: string;
  cifrada: boolean | null;
}

type ErroresImportacion = Partial<Record<"archivo" | "frase_paso" | "general", string>>;

function interpretarError({ campo, mensaje }: ErrorApp): ErroresImportacion {
  const version = /^Versión de formato no soportada \(archivo tiene versión (\d+), aplicación soporta (\d+)\)\.?$/i.exec(mensaje);
  if (version) {
    return { archivo: `La copia usa la versión ${version[1]} y esta aplicación admite la versión ${version[2]}.` };
  }
  if (mensaje === ERROR_FRASE_BACKEND || mensaje === `${ERROR_FRASE_BACKEND}.`) {
    return { frase_paso: "Contraseña incorrecta o archivo dañado." };
  }
  if (campo === "archivo" || campo === "ruta_archivo") {
    return { archivo: "No se pudo leer la copia. Comprueba que el archivo esté disponible." };
  }
  if (campo === "formato") {
    return { archivo: "La copia está dañada, contiene eventos inválidos o usa un formato incompatible." };
  }
  if (campo === "frase_paso" || campo === "frase_de_paso") {
    return { frase_paso: "Escribe la contraseña del respaldo." };
  }
  return { general: "No se pudo procesar la copia de seguridad. Intenta de nuevo." };
}

function FormularioImportacion({ onCerrar }: { onCerrar: () => void }) {
  const avisarCambioLibro = useAvisarCambioLibro();
  const [archivo, setArchivo] = useState<ArchivoSeleccionado | null>(null);
  const [frase, setFrase] = useState("");
  const [ocupacion, setOcupacion] = useState<"selector" | "importacion" | null>(null);
  const [errores, setErrores] = useState<ErroresImportacion>({});
  const [resultado, setResultado] = useState<ResumenImportacionDto | null>(null);
  const ocupado = ocupacion !== null;
  const pedirFrase = archivo !== null && archivo.cifrada !== false;

  async function elegirArchivo() {
    if (ocupado) return;
    setOcupacion("selector");
    try {
      const ruta = await open({ title: "Seleccionar copia de seguridad", multiple: false });
      if (ruta === null) return;
      setArchivo(null);
      setFrase("");
      setErrores({});
      try {
        const { cifrada } = await inspeccionarCopiaSeguridad(ruta);
        setArchivo({ ruta, cifrada });
      } catch (e) {
        const error = e as ErrorApp;
        // Si el comando no está disponible, la importación determina el formato al leer la copia.
        if (error.campo === null && error.mensaje.toLowerCase() === "command inspeccionar_copia_seguridad not found") {
          setArchivo({ ruta, cifrada: null });
        } else {
          const erroresInspeccion = interpretarError(error);
          setErrores({ archivo: erroresInspeccion.archivo ?? erroresInspeccion.frase_paso ?? erroresInspeccion.general });
        }
      }
    } catch {
      setErrores({ archivo: "No se pudo abrir el selector de archivos." });
    } finally {
      setOcupacion(null);
    }
  }

  async function importar(evento: FormEvent<HTMLFormElement>) {
    evento.preventDefault();
    if (ocupado) return;
    if (!archivo) {
      setErrores({ archivo: "Selecciona la copia que quieres importar." });
      return;
    }
    // La contraseña de una copia existente debe llegar tal cual al motor de descifrado.
    if (archivo.cifrada === true && frase.length === 0) {
      setErrores({ frase_paso: "Escribe la contraseña del respaldo." });
      return;
    }

    setErrores({});
    setOcupacion("importacion");
    try {
      const resumen = await importarCopiaSeguridad({
        ruta_archivo: archivo.ruta,
        frase_paso: pedirFrase && frase.length > 0 ? frase : null,
      });
      setFrase("");
      setResultado(resumen);
      if (resumen.nuevos > 0) avisarCambioLibro("personal");
    } catch (e) {
      const erroresImportacion = interpretarError(e as ErrorApp);
      if (erroresImportacion.frase_paso && archivo.cifrada === false) {
        // El archivo puede haber cambiado desde que se inspeccionó.
        setArchivo({ ...archivo, cifrada: null });
      }
      setErrores(erroresImportacion);
    } finally {
      setOcupacion(null);
    }
  }

  if (resultado) {
    const { nuevos, repetidos, rechazados, motivo_rechazos } = resultado;
    return (
      <Modal
        titulo="Importación completada"
        onCerrar={onCerrar}
        pie={<button type="button" className="boton boton--primario" onClick={onCerrar} autoFocus>Cerrar</button>}
      >
        <dl className="configuracion-resultado-copia" aria-label="Eventos de la copia">
          <div className="tarjeta"><dt>Nuevos</dt><dd>{nuevos}</dd></div>
          <div className="tarjeta"><dt>Ya existían</dt><dd>{repetidos}</dd></div>
          <div className="tarjeta"><dt>Rechazados</dt><dd>{rechazados}</dd></div>
        </dl>
        {motivo_rechazos.length > 0 && (
          <section className="configuracion-rechazos-copia" aria-labelledby="motivos-importacion">
            <h3 id="motivos-importacion">Motivos de rechazo</h3>
            <ul>
              {motivo_rechazos.map((motivo, indice) => <li key={indice}>{motivo}</li>)}
            </ul>
          </section>
        )}
      </Modal>
    );
  }

  return (
    <Modal
      titulo="Importar copia de seguridad"
      subtitulo="Agrega los eventos de una copia y conserva los de tu libro actual."
      onCerrar={onCerrar}
      bloqueado={ocupado}
      pie={
        <>
          <button type="button" className="boton boton--secundario" onClick={onCerrar} disabled={ocupado}>Cancelar</button>
          <button type="submit" form={ID_FORMULARIO} className="boton boton--primario" disabled={ocupado}>
            {ocupacion === "importacion" ? "Importando…" : "Importar copia"}
          </button>
        </>
      }
    >
      <form id={ID_FORMULARIO} className="configuracion-formulario-copia" onSubmit={importar} aria-busy={ocupado} noValidate>
        <SelectorRuta
          id="importacion-archivo"
          etiqueta="Archivo de respaldo"
          accion="Seleccionar archivo"
          ruta={archivo?.ruta ?? null}
          error={errores.archivo}
          ocupado={ocupado}
          onElegir={elegirArchivo}
          autoFocus
        />
        {pedirFrase && (
          <CampoFormulario
            etiqueta="Contraseña del respaldo"
            htmlFor="importacion-frase"
            error={errores.frase_paso}
            ayuda={archivo.cifrada === null ? "Si la copia está cifrada, escribe su contraseña." : undefined}
          >
            <input
              id="importacion-frase"
              type="password"
              autoComplete="off"
              value={frase}
              required={archivo.cifrada === true}
              aria-invalid={Boolean(errores.frase_paso)}
              disabled={ocupado}
              onChange={(evento) => {
                setFrase(evento.target.value);
                setErrores((actuales) => ({ ...actuales, frase_paso: undefined }));
              }}
            />
          </CampoFormulario>
        )}
        {archivo?.cifrada === false && (
          <p className="configuracion-aviso-copia"><Icono nombre="info" />Esta copia se guardó sin cifrar.</p>
        )}
        {errores.general && <MensajeError mensaje={errores.general} />}
      </form>
    </Modal>
  );
}

export default FormularioImportacion;
