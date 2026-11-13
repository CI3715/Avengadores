// useSesion.tsx — Estado de la sesión compartido por toda la app (Entrega 5, RF-SOC-02, RF-SOC-03).
// <SesionProvider> envuelve la app y, al abrirla, revisa si hay una sesión guardada (GET /usuarios/yo).
// Cualquier componente usa useSesion() para saber si hay usuario, iniciar sesión, registrarse o cerrar sesión,
// y para abrir las ventanas "Iniciar sesión", "Crear cuenta" o "Mi perfil" (las dibuja <VentanasSesion> en App).
// Usa el contexto de React (sin Redux ni Zustand, RES-06). Registrarse es opcional: sin sesión todo lo personal sigue funcionando.
//
// Estados posibles:
//  - "comprobando": se está revisando la sesión guardada al abrir la app
//  - "sin-sesion":  no hay sesión (o venció; entonces sesionVencida = true para mostrar el aviso)
//  - "activa":      hay usuario con sesión vigente
//  - "sin-conexion": hay una sesión guardada pero el servidor no responde (RNF-17); se puede volver a intentar
import { createContext, useCallback, useContext, useEffect, useState, type ReactNode } from "react";
import {
  cerrarSesion as cerrarSesionServicio,
  iniciarSesion as iniciarSesionServicio,
  obtenerSesionActiva,
  registrarUsuario,
} from "../servicios/sesionServicio";
import type {
  InicioSesionPayload,
  RegistroPayload,
  SesionActivaDto,
  UsuarioRegistradoDto,
} from "../tipos/sesion";
import type { ErrorApp } from "../tipos/errores";

export type EstadoSesion = "comprobando" | "sin-sesion" | "activa" | "sin-conexion";

// Ventanas de la sesión que se pueden abrir desde cualquier parte (menú de usuario, aviso de sesión vencida, Amigos…)
export type VentanaSesion = "iniciar-sesion" | "crear-cuenta" | "perfil";

interface ValorSesion {
  estado: EstadoSesion;
  usuario: SesionActivaDto | null;  // datos del usuario cuando la sesión está activa
  sesionVencida: boolean;           // true si el servidor dijo que la sesión venció: hay que mostrar el aviso
  iniciarSesion: (payload: InicioSesionPayload) => Promise<SesionActivaDto>;     // lanza ErrorApp si falla
  registrarse: (payload: RegistroPayload) => Promise<UsuarioRegistradoDto>;      // lanza ErrorApp si falla
  cerrarSesion: () => Promise<void>;
  comprobarSesion: () => Promise<void>; // vuelve a preguntar al servidor (al abrir la app, "Reintentar", "Mi perfil")
  marcarSesionVencida: () => void;      // otra llamada al servidor (amigos, grupos) respondió que la sesión venció
  descartarAvisoVencida: () => void;
  ventana: VentanaSesion | null;        // ventana de sesión abierta (null si ninguna)
  abrirVentana: (ventana: VentanaSesion) => void;
  cerrarVentana: () => void;
}

const ContextoSesion = createContext<ValorSesion | null>(null);

export function SesionProvider({ children }: { children: ReactNode }) {
  const [estado, setEstado] = useState<EstadoSesion>("comprobando");
  const [usuario, setUsuario] = useState<SesionActivaDto | null>(null);
  const [sesionVencida, setSesionVencida] = useState(false);
  const [ventana, setVentana] = useState<VentanaSesion | null>(null);

  // Pregunta a Rust por la sesión guardada; Rust consulta GET /usuarios/yo con el token del llavero
  const comprobarSesion = useCallback(async () => {
    try {
      const sesion = await obtenerSesionActiva();
      setUsuario(sesion);
      setEstado(sesion ? "activa" : "sin-sesion");
    } catch (e) {
      const error = e as ErrorApp;
      if (error.campo === "sesion") {
        // El token venció: Rust ya lo borró del llavero. Se avisa, pero lo personal sigue funcionando
        setUsuario(null);
        setEstado("sin-sesion");
        setSesionVencida(true);
      } else {
        // El servidor no responde: la sesión guardada no se puede comprobar ahora
        setEstado("sin-conexion");
      }
    }
  }, []);

  // Al abrir la app se recuerda la sesión si el token sigue vigente
  useEffect(() => {
    comprobarSesion();
  }, [comprobarSesion]);

  const iniciarSesion = useCallback(async (payload: InicioSesionPayload) => {
    const sesion = await iniciarSesionServicio(payload);
    setUsuario(sesion);
    setEstado("activa");
    setSesionVencida(false);
    return sesion;
  }, []);

  // Solo crea el usuario; para entrar hay que iniciar sesión después (como pide el flujo de la Entrega 5)
  const registrarse = useCallback((payload: RegistroPayload) => registrarUsuario(payload), []);

  const cerrarSesion = useCallback(async () => {
    await cerrarSesionServicio();
    setUsuario(null);
    setEstado("sin-sesion");
  }, []);

  // Rust ya borró el token del llavero; aquí se olvida al usuario y se muestra el aviso
  const marcarSesionVencida = useCallback(() => {
    setUsuario(null);
    setEstado("sin-sesion");
    setSesionVencida(true);
  }, []);

  const descartarAvisoVencida = useCallback(() => setSesionVencida(false), []);
  const abrirVentana = useCallback((nueva: VentanaSesion) => setVentana(nueva), []);
  const cerrarVentana = useCallback(() => setVentana(null), []);

  return (
    <ContextoSesion.Provider
      value={{
        estado,
        usuario,
        sesionVencida,
        iniciarSesion,
        registrarse,
        cerrarSesion,
        comprobarSesion,
        marcarSesionVencida,
        descartarAvisoVencida,
        ventana,
        abrirVentana,
        cerrarVentana,
      }}
    >
      {children}
    </ContextoSesion.Provider>
  );
}

// Devuelve el estado de la sesión; solo funciona dentro de <SesionProvider>
export function useSesion(): ValorSesion {
  const valor = useContext(ContextoSesion);
  if (!valor) {
    throw new Error("useSesion debe usarse dentro de <SesionProvider>");
  }
  return valor;
}
