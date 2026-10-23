// MainPage.tsx — Contenedor del área principal a la derecha de la SideBar. 
// Aquí se renderiza la pantalla activa (MisCuentasPantalla, EstadoServidorPantalla...), que trae su propia CabeceraPagina.
import type { ReactNode } from "react";

interface MainPageProps {
  children: ReactNode; //contenido de la pantalla activa, que trae su propia cabecera y contenido
}

function MainPage({ children }: MainPageProps) {
  return <main className="page">{children}</main>;
}

export default MainPage
