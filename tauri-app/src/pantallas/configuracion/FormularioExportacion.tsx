import { useState, type FormEvent } from "react";
import { save } from "@tauri-apps/plugin-dialog";
import CampoFormulario from "../../componentes/comunes/CampoFormulario";
import Icono from "../../componentes/comunes/Icono";
import MensajeError from "../../componentes/comunes/MensajeError";
import Modal from "../../componentes/comunes/Modal";
import { exportarCopiaSeguridad } from "../../servicios/copiasSeguridadServicio";
import type { ErrorApp } from "../../tipos/errores";
import { esFalloCifradoRespaldo, mensajeContrasenaRespaldo } from "../../utilidades/mensajesRespaldo";
import SelectorRuta from "./SelectorRuta";
import { validarContrasenaNueva } from "./validarContrasenaNueva";

const ID_FORMULARIO = "formulario-exportacion";
type ErroresExportacion = Partial<Record<"archivo" | "frase_paso" | "confirmacion" | "general", string>>;

function FormularioExportacion({ onCerrar }: { onCerrar: () => void }) {
  const [cifrada, setCifrada] = useState(true);
  const [frase, setFrase] = useState("");
  const [confirmacion, setConfirmacion] = useState("");
  const [ruta, setRuta] = useState<string | null>(null);
  const [ocupacion, setOcupacion] = useState<"selector" | "exportacion" | null>(null);
  const [errores, setErrores] = useState<ErroresExportacion>({});
  const [resultado, setResultado] = useState<number | null>(null);
  const ocupado = ocupacion !== null;

  function cambiarTipo(nuevaCifrada: boolean) {
    setCifrada(nuevaCifrada);
    setFrase("");
    setConfirmacion("");
    setRuta(null);
    setErrores({});
  }

  async function elegirArchivo() {
    if (ocupado) return;
    setOcupacion("selector");
    try {
      const destino = await save({
        title: "Guardar copia de seguridad",
        defaultPath: cifrada ? "cuentas-claras.ccbk" : "cuentas-claras.jsonl",
        filters: cifrada
          ? [{ name: "Copia cifrada", extensions: ["ccbk"] }]
          : [{ name: "Copia sin cifrar", extensions: ["jsonl"] }],
      });
      if (destino !== null) {
        setRuta(destino);
        setErrores((actuales) => ({ ...actuales, archivo: undefined, general: undefined }));
      }
    } catch {
      setErrores((actuales) => ({ ...actuales, archivo: "No se pudo abrir el selector de archivos." }));
    } finally {
      setOcupacion(null);
    }
  }

  async function exportar(evento: FormEvent<HTMLFormElement>) {
    evento.preventDefault();
    if (ocupado) return;

    const validacion: ErroresExportacion = {};
    if (cifrada) {
      const errorContrasena = validarContrasenaNueva(frase);
      if (errorContrasena) validacion.frase_paso = errorContrasena;
      if (confirmacion !== frase || confirmacion.length === 0) {
        validacion.confirmacion = "Las contraseñas deben coincidir.";
      }
    }
    if (!ruta) validacion.archivo = "Elige dónde guardar la copia.";
    setErrores(validacion);
    if (!ruta || Object.keys(validacion).length > 0) return;

    setOcupacion("exportacion");
    try {
      const eventos = await exportarCopiaSeguridad({ ruta_archivo: ruta, frase_paso: cifrada ? frase : null });
      setFrase("");
      setConfirmacion("");
      setResultado(eventos);
    } catch (e) {
      const { campo, mensaje } = e as ErrorApp;
      if (campo === "cifrador" || campo === "cifrado" || (campo === "archivo" && esFalloCifradoRespaldo(mensaje))) {
        setErrores({ general: "No se pudo cifrar la copia de seguridad. Intenta de nuevo." });
      } else if (campo === "archivo" || campo === "ruta_archivo") {
        setErrores({ archivo: "No se pudo escribir la copia en esa ubicación. Comprueba los permisos o elige otro destino." });
      } else if (campo === "frase_paso" || campo === "frase_de_paso") {
        setErrores({ frase_paso: mensajeContrasenaRespaldo(mensaje, "Revisa la contraseña e intenta de nuevo.") });
      } else {
        setErrores({ general: "No se pudo exportar la copia de seguridad. Intenta de nuevo." });
      }
    } finally {
      setOcupacion(null);
    }
  }

  if (resultado !== null) {
    return (
      <Modal
        titulo="Copia de seguridad exportada"
        onCerrar={onCerrar}
        pie={<button type="button" className="boton boton--primario" onClick={onCerrar} autoFocus>Cerrar</button>}
      >
        <p className="aviso-exito" role="status">
          <Icono nombre="check" />
          {resultado === 1 ? "1 evento exportado." : `${resultado} eventos exportados.`}
        </p>
        <p className="configuracion-ruta-copia"><strong>Archivo</strong> {ruta}</p>
      </Modal>
    );
  }

  return (
    <Modal
      titulo="Exportar copia de seguridad"
      subtitulo="Guarda todos los eventos de tu libro en un archivo."
      onCerrar={onCerrar}
      bloqueado={ocupado}
      pie={
        <>
          <button type="button" className="boton boton--secundario" onClick={onCerrar} disabled={ocupado}>Cancelar</button>
          <button type="submit" form={ID_FORMULARIO} className="boton boton--primario" disabled={ocupado}>
            {ocupacion === "exportacion" ? "Exportando…" : "Exportar copia"}
          </button>
        </>
      }
    >
      <form id={ID_FORMULARIO} className="configuracion-formulario-copia" onSubmit={exportar} aria-busy={ocupado} noValidate>
        <fieldset className="configuracion-tipos-copia" disabled={ocupado}>
          <legend className="campo-etiqueta">Protección del archivo</legend>
          <label className="configuracion-tipo-copia">
            <input type="radio" name="tipo-copia" checked={cifrada} onChange={() => cambiarTipo(true)} autoFocus />
            Copia cifrada (recomendada)
          </label>
          <label className="configuracion-tipo-copia">
            <input type="radio" name="tipo-copia" checked={!cifrada} onChange={() => cambiarTipo(false)} />
            Copia sin cifrar
          </label>
        </fieldset>
        {cifrada ? (
          <>
            <CampoFormulario etiqueta="Contraseña del respaldo" htmlFor="exportacion-frase" error={errores.frase_paso} ayuda="Mínimo 12 caracteres.">
              <input
                id="exportacion-frase"
                type="password"
                autoComplete="new-password"
                value={frase}
                aria-invalid={Boolean(errores.frase_paso)}
                disabled={ocupado}
                onChange={(evento) => {
                  setFrase(evento.target.value);
                  setErrores((actuales) => ({ ...actuales, frase_paso: undefined, confirmacion: undefined }));
                }}
              />
            </CampoFormulario>
            <CampoFormulario etiqueta="Repite la contraseña" htmlFor="exportacion-confirmacion" error={errores.confirmacion}>
              <input
                id="exportacion-confirmacion"
                type="password"
                autoComplete="new-password"
                value={confirmacion}
                aria-invalid={Boolean(errores.confirmacion)}
                disabled={ocupado}
                onChange={(evento) => {
                  setConfirmacion(evento.target.value);
                  setErrores((actuales) => ({ ...actuales, confirmacion: undefined }));
                }}
              />
            </CampoFormulario>
            <p className="configuracion-aviso-copia"><Icono nombre="alerta" />Si olvidas la contraseña, perderás el acceso a esta copia.</p>
          </>
        ) : (
          <p className="configuracion-aviso-copia"><Icono nombre="alerta" />Cualquier persona con acceso al archivo podrá leer tu información financiera.</p>
        )}
        <SelectorRuta
          id="exportacion-archivo"
          etiqueta="Ubicación del archivo"
          accion="Elegir ubicación"
          ruta={ruta}
          error={errores.archivo}
          ocupado={ocupado}
          onElegir={elegirArchivo}
        />
        {errores.general && <MensajeError mensaje={errores.general} />}
      </form>
    </Modal>
  );
}

export default FormularioExportacion;
