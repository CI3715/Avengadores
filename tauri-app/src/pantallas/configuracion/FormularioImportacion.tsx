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
import { esFalloCifradoRespaldo, mensajeVersionRespaldo } from "../../utilidades/mensajesRespaldo";
import SelectorRuta from "./SelectorRuta";

const ID_FORMULARIO = "formulario-importacion";

interface ArchivoSeleccionado {
  ruta: string;
  cifrada: boolean;
}

type ErroresImportacion = Partial<Record<"archivo" | "frase_paso" | "general", string>>;

const ERRORES_LECTURA = new Map([
  ["Ruta de archivo no suministrada", "Selecciona la copia que quieres importar."],
  ["El archivo de respaldo no existe en la ruta indicada.", "El archivo de respaldo no existe en la ruta indicada."],
  ["No tienes permisos para leer el archivo de respaldo.", "No tienes permisos para leer el archivo de respaldo."],
  ["El archivo de respaldo está vacío.", "El archivo de respaldo está vacío."],
  ["El archivo de respaldo está vacío", "El archivo de respaldo está vacío."],
]);
const ERRORES_FORMATO = new Set([
  "El archivo no es una copia de respaldo válida de Cuentas Claras.",
  "Formato de archivo de respaldo no reconocido.",
  "Encabezado de respaldo no reconocido.",
]);

function mensajeInspeccion({ campo, mensaje }: ErrorApp): string {
  if (campo === "cifrado") return "El archivo cifrado está truncado o dañado.";
  if (campo === "formato") {
    return mensajeVersionRespaldo(mensaje, "copia")
      ?? (ERRORES_FORMATO.has(mensaje) ? mensaje : "El archivo no es una copia de respaldo válida de Cuentas Claras.");
  }
  if (campo === "archivo" || campo === "ruta_archivo") {
    return ERRORES_LECTURA.get(mensaje) ?? "No se pudo leer la copia. Comprueba que el archivo esté disponible.";
  }
  return "No se pudo revisar la copia de seguridad. Intenta de nuevo.";
}

function interpretarError({ campo, mensaje }: ErrorApp, cifrada: boolean): ErroresImportacion {
  if (campo === "frase_paso" || campo === "frase_de_paso") {
    return { frase_paso: "Escribe la contraseña del respaldo." };
  }
  if (campo === "cifrado" || (campo === "archivo" && esFalloCifradoRespaldo(mensaje))) {
    return cifrada ? { frase_paso: "Contraseña incorrecta o archivo dañado." }
      : { archivo: "La copia de seguridad está dañada o cambió desde que la seleccionaste." };
  }
  if (campo === "archivo" || campo === "formato" || campo === "ruta_archivo") {
    const version = mensajeVersionRespaldo(mensaje, "copia");
    if (version) return { archivo: version };
    const linea = /^Línea (\d{1,10}) inválida en respaldo NDJSON:/.exec(mensaje);
    if (linea) return { archivo: `La copia contiene un evento inválido en la línea ${linea[1]}.` };
    if (mensaje.startsWith("Cantidad de eventos no coincide con la cabecera:")) {
      return { archivo: "La cantidad de eventos de la copia no coincide con su encabezado." };
    }
    if (mensaje === "Cabecera de respaldo con fecha inválida" || mensaje === "Cabecera de respaldo con cantidad de eventos inválida") {
      return { archivo: "La copia contiene un encabezado inválido." };
    }
    return { archivo: mensajeInspeccion({ campo, mensaje }) };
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
  const pedirFrase = archivo?.cifrada ?? false;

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
        setErrores({ archivo: mensajeInspeccion(e as ErrorApp) });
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
    if (archivo.cifrada && frase.length === 0) {
      setErrores({ frase_paso: "Escribe la contraseña del respaldo." });
      return;
    }

    setErrores({});
    setOcupacion("importacion");
    try {
      const resumen = await importarCopiaSeguridad({
        ruta_archivo: archivo.ruta,
        frase_paso: archivo.cifrada ? frase : null,
      });
      setFrase("");
      setResultado(resumen);
      if (resumen.nuevos > 0) avisarCambioLibro("personal");
    } catch (e) {
      const erroresImportacion = interpretarError(e as ErrorApp, archivo.cifrada);
      if (erroresImportacion.frase_paso && !archivo.cifrada) {
        setArchivo({ ...archivo, cifrada: true });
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
          <button type="submit" form={ID_FORMULARIO} className="boton boton--primario" disabled={ocupado || !archivo}>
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
          >
            <input
              id="importacion-frase"
              type="password"
              autoComplete="off"
              value={frase}
              required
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
