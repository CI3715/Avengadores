import type { CopiaSeguridadPayload, InspeccionCopiaSeguridadDto, ResumenImportacionDto } from "../tipos/copiaSeguridad";
import { invocar } from "./invocar";

// Devuelve la cantidad de eventos que Rust escribió en el archivo.
export function exportarCopiaSeguridad(payload: CopiaSeguridadPayload): Promise<number> {
  return invocar<number>("exportar_copia_seguridad", { payload }, { registrarDetalleError: false });
}

export function importarCopiaSeguridad(payload: CopiaSeguridadPayload): Promise<ResumenImportacionDto> {
  return invocar<ResumenImportacionDto>("importar_copia_seguridad", { payload }, { registrarDetalleError: false });
}

// Contrato propuesto para detectar el formato por su contenido. Pendiente en Rust.
export function inspeccionarCopiaSeguridad(rutaArchivo: string): Promise<InspeccionCopiaSeguridadDto> {
  return invocar<InspeccionCopiaSeguridadDto>(
    "inspeccionar_copia_seguridad",
    { rutaArchivo },
    { registrarDetalleError: false },
  );
}
