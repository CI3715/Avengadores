// Contratos de Tauri para sincronizar el libro entre dispositivos del mismo usuario.
export type TipoDestinoSincronizacionPersonal = "CARPETA" | "GIT";

export interface ConfigurarSincronizacionPersonalPayload {
  tipo_destino: TipoDestinoSincronizacionPersonal;
  ruta_destino: string;
  url_git?: string | null;
  rama_git?: string | null;
  frase_paso?: string | null;
  credenciales_git?: string | null;
  borrar_credenciales_git?: boolean;
}

export interface ConfiguracionSincronizacionPersonalDto {
  tipo_destino: TipoDestinoSincronizacionPersonal | "" | null;
  ruta_destino: string | null;
  url_git: string | null;
  rama_git: string | null;
  tiene_frase_paso: boolean;
  tiene_credenciales_git: boolean;
  ultima_sincronizacion: string | null;
}

export interface ResultadoSincronizacionPersonalDto {
  enviados: number;
  recibidos: number;
  rechazados: number;
  fecha: string;
  motivo_rechazos: string[];
}
