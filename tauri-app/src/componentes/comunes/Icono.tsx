// Icono.tsx — Íconos SVG propios de la app (sin librerías externas). Uso: <Icono nombre="banco" />. Toman el color del texto (currentColor); para agregar uno nuevo, añadir su nombre y su dibujo en "trazos".
import type { ReactNode } from "react";

// Lista de nombres válidos
export type NombreIcono =
  | "billetera"
  | "servidor"
  | "efectivo"
  | "banco"
  | "billetera_digital"
  | "candado"
  | "usuario"
  | "mas"
  | "cerrar"
  | "alerta"
  | "info"
  | "volver"
  | "siguiente"
  | "gasto"
  | "ingreso"
  | "patrimonio"
  | "intercambiar"
  | "papelera"
  | "abajo"
  | "escudo"
  | "destello"
  | "actividad"
  | "entrar"
  | "salir"
  | "recargar"
  | "git"
  | "carpeta"
  | "engranaje"
  | "exportar"
  | "importar"
  | "amigos"
  | "buscar"
  | "check"
  | "sin-conexion"
  | "grupo"
  | "recibo"
  | "campana";

// Dibujos de cada ícono, en una cuadrícula de 24x24
const trazos: Record<NombreIcono, ReactNode> = {
  billetera: (
    <>
      <rect x="3" y="6" width="18" height="13" rx="2" />
      <path d="M3 10h18" />
      <path d="M6 6V5a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v1" />
      <circle cx="16.5" cy="14.5" r="1" />
    </>
  ),
  servidor: (
    <>
      <rect x="4" y="4" width="16" height="6" rx="1.5" />
      <rect x="4" y="14" width="16" height="6" rx="1.5" />
      <path d="M8 7h.01M8 17h.01" />
    </>
  ),
  // Tipos de cuenta: efectivo, banco y billetera digital.
  efectivo: (
    <>
      <rect x="2.5" y="6.5" width="19" height="11" rx="2" />
      <circle cx="12" cy="12" r="2.5" />
      <path d="M6 10v4M18 10v4" />
    </>
  ),
  banco: (
    <>
      <path d="M3 9.5 12 4l9 5.5" />
      <path d="M4 20h16" />
      <path d="M6 11v6M10 11v6M14 11v6M18 11v6" />
    </>
  ),
  billetera_digital: (
    <>
      <rect x="7" y="2.5" width="10" height="19" rx="2" />
      <path d="M11 18h2" />
    </>
  ),
  // Indicadores generales (datos locales / usuario local)
  candado: (
    <>
      <rect x="5" y="11" width="14" height="10" rx="2" />
      <path d="M8 11V7.5a4 4 0 0 1 8 0V11" />
    </>
  ),
  usuario: (
    <>
      <circle cx="12" cy="8" r="4" />
      <path d="M4 21c0-4 3.6-6.5 8-6.5s8 2.5 8 6.5" />
    </>
  ),
  // Escudo con una marca: aviso "Primero, tu privacidad."
  escudo: (
    <>
      <path d="M12 21s7.5-3.6 7.5-9.5V5.6L12 3 4.5 5.6v5.9C4.5 17.4 12 21 12 21z" />
      <path d="m9 12 2 2 4-4" />
    </>
  ),
  // Estrella de cuatro puntas: título "Tu panorama financiero" del banner de Mis cuentas
  destello: (
    <>
      <path d="M12 3.5 13.7 10l6.3 2-6.3 2L12 20.5 10.3 14 4 12l6.3-2z" />
      <path d="M19 3v3M17.5 4.5h3" />
    </>
  ),
  // Línea de pulso: tarjeta "Actividad reciente"
  actividad: <path d="M3 12h4l3-7 4 14 3-7h4" />,
  // Sesión: entrar (flecha hacia la puerta) y salir (flecha hacia afuera)
  entrar: (
    <>
      <path d="M14 4h4a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2h-4" />
      <path d="M10 16l4-4-4-4M14 12H4" />
    </>
  ),
  salir: (
    <>
      <path d="M10 4H6a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h4" />
      <path d="M15 16l4-4-4-4M19 12H9" />
    </>
  ),
  // Flecha en círculo: volver a intentar
  recargar: (
    <>
      <path d="M20 12a8 8 0 1 1-2.3-5.7" />
      <path d="M20 4v4h-4" />
    </>
  ),
  // Configuración y acciones sobre el archivo de respaldo.
  engranaje: (
    <>
      <path d="M10 3h4l.6 2.5 1.6.9 2.5-.7 2 3.5-1.8 1.8v2l1.8 1.8-2 3.5-2.5-.7-1.6.9L14 21h-4l-.6-2.5-1.6-.9-2.5.7-2-3.5L5.1 13v-2L3.3 9.2l2-3.5 2.5.7 1.6-.9z" />
      <circle cx="12" cy="12" r="3" />
    </>
  ),
  exportar: <path d="M12 16V3m-4 4 4-4 4 4M4 16v4h16v-4" />,
  importar: <path d="M12 3v13m-4-4 4 4 4-4M4 16v4h16v-4" />,
  git: (
    <>
      <circle cx="7" cy="5" r="2" />
      <circle cx="17" cy="6" r="2" />
      <circle cx="7" cy="19" r="2" />
      <path d="M7 7v10m10-9a7 7 0 0 1-7 7H7" />
    </>
  ),
  carpeta: <path d="M3 6a2 2 0 0 1 2-2h4l2 3h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z" />,
  // Dos personas: pantalla "Amigos"
  amigos: (
    <>
      <circle cx="9" cy="8" r="3.5" />
      <path d="M2.5 20c0-3.6 2.9-6 6.5-6s6.5 2.4 6.5 6" />
      <path d="M16 4.6a3.5 3.5 0 0 1 0 6.8M18 14.3c2.1.7 3.5 2.8 3.5 5.7" />
    </>
  ),
  // Lupa: buscar un usuario
  buscar: (
    <>
      <circle cx="11" cy="11" r="6.5" />
      <path d="m20 20-4.4-4.4" />
    </>
  ),
  // Marca de visto: amistad confirmada
  check: <path d="m5 12.5 4.5 4.5L19 7.5" />,
  // Cuadro con personas: pantalla "Grupos"
  grupo: (
    <>
      <rect x="3" y="3" width="18" height="18" rx="4" />
      <circle cx="9" cy="10" r="2" />
      <path d="M5.5 17c.5-1.8 1.8-2.8 3.5-2.8s3 1 3.5 2.8M15.5 9h3M15.5 12.5h3" />
    </>
  ),
  // Recibo: un gasto compartido
  recibo: (
    <>
      <path d="M5 3v18l2.5-1.5L10 21l2-1.5 2 1.5 2.5-1.5L19 21V3l-2.5 1.5L14 3l-2 1.5L10 3 7.5 4.5z" />
      <path d="M8.5 10h7M8.5 14h5" />
    </>
  ),
  // Campana: invitaciones por responder
  campana: (
    <>
      <path d="M18 8.5a6 6 0 0 0-12 0c0 6.5-3 7.5-3 7.5h18s-3-1-3-7.5" />
      <path d="M10.3 20a2 2 0 0 0 3.4 0" />
    </>
  ),
  // Señal tachada: sin conexión con el servidor
  "sin-conexion": (
    <>
      <path d="m3 3 18 18" />
      <path d="M8.5 8.7A13 13 0 0 1 21 9.5M3 9.5a13 13 0 0 1 2.4-1.5M6 13a8.5 8.5 0 0 1 4-2M14.5 11.4A8.5 8.5 0 0 1 18 13" />
      <path d="M9.5 16.5a3.5 3.5 0 0 1 5 0M12 20h.01" />
    </>
  ),
  // Acciones y mensajes.
  mas: <path d="M12 5v14M5 12h14" />,
  cerrar: <path d="M6 6l12 12M18 6 6 18" />,
  alerta: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="M12 7.5v5.5M12 16.5h.01" />
    </>
  ),
  info: (
    <>
      <circle cx="12" cy="12" r="9" />
      <path d="M12 11v5.5M12 7.5h.01" />
    </>
  ),
  // Flechas de navegación: volver atrás y abrir un elemento
  volver: <path d="M15 5l-7 7 7 7" />,
  siguiente: <path d="M9 5l7 7-7 7" />,
  // Flecha hacia abajo: indica que un botón despliega opciones
  abajo: <path d="M6 9l6 6 6-6" />,
  // Tipos de movimiento: el dinero sale (gasto) o entra (ingreso)
  gasto: <path d="M12 19V5M6 11l6-6 6 6" />,
  ingreso: <path d="M12 5v14M6 13l6 6 6-6" />,
  // Papelera: eliminar (por ejemplo, una tasa registrada por error)
  papelera: (
    <>
      <path d="M4 7h16M10 11v6M14 11v6" />
      <path d="M6 7l1 13h10l1-13M9 7V4h6v3" />
    </>
  ),
  // Dos flechas opuestas: intercambiar la moneda de origen y la de destino
  intercambiar: <path d="M4 8h14l-3-3M20 16H6l3 3" />,
  // Gráfico circular con una porción separada: pantalla "Patrimonio"
  patrimonio: (
    <>
      <path d="M12 3a9 9 0 1 0 9 9h-9z" />
      <path d="M15 3.5A9 9 0 0 1 20.5 9H15z" />
    </>
  ),
};

interface IconoProps {
  nombre: NombreIcono;
  tamano?: number;
  className?: string;
}

// Componente  para mostrar un ícono SVG según el nombre proporcionado, con tamaño y clase opcionales
function Icono({ nombre, tamano = 18, className }: IconoProps) {
  return (
    <svg
      className={className}
      width={tamano}
      height={tamano}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.8}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {trazos[nombre]}
    </svg>
  );
}

export default Icono
