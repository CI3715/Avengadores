// useCategorias.ts — Hook que carga el catálogo de categorías (de fábrica + personalizadas) y expone { categorias, cargando, error, recargar, crearCategoria }.
// Lo usa el formulario de movimiento para llenar el selector de categoría.
import { useAlCambiarLibro, useAvisarCambioLibro } from "./useCambiosLibro";
import { useUltimaConsulta } from "./useUltimaConsulta";
import { useCallback, useEffect, useState } from "react";
import { crearCategoria as crearCategoriaServicio, listarCategorias } from "../servicios/categoriasServicio";
import type { CategoriaDto, CrearCategoriaPayload } from "../tipos/categoria";
import type { ErrorApp } from "../tipos/errores";

export function useCategorias(incluirArchivadas = false) {
  const avisarCambioLibro = useAvisarCambioLibro();
  const [categorias, setCategorias] = useState<CategoriaDto[]>([]);
  const [cargando, setCargando] = useState(true);
  const [error, setError] = useState<ErrorApp | null>(null);

  // Pide al núcleo el catálogo con el filtro de archivadas solicitado.
  const iniciarConsulta = useUltimaConsulta();
  const recargar = useCallback(async () => {
    const esUltima = iniciarConsulta();
    setCargando(true);
    setError(null);
    try {
      const respuesta = await listarCategorias(incluirArchivadas);
      if (esUltima()) setCategorias(respuesta);
    } catch (e) {
      if (esUltima()) setError(e as ErrorApp);
    } finally {
      if (esUltima()) setCargando(false);
    }
  }, [incluirArchivadas, iniciarConsulta]);

  // Carga las categorías al montar el componente que usa el hook
  useEffect(() => {
    recargar();
  }, [recargar]);

  useAlCambiarLibro(recargar, "personal");

  // Mantiene seleccionable el DTO recién creado mientras llega la recarga del catálogo.
  // Devuelve la categoría creada para que el formulario pueda dejarla seleccionada.
  // Si el núcleo la rechaza (nombre vacío o repetido), lanza el ErrorApp.
  const crearCategoria = useCallback(
    async (payload: CrearCategoriaPayload): Promise<CategoriaDto> => {
      const categoria = await crearCategoriaServicio(payload);
      iniciarConsulta();
      setCategorias((actuales) => [...actuales.filter((actual) => actual.id !== categoria.id), categoria]);
      avisarCambioLibro("personal");
      return categoria;
    },
    [iniciarConsulta, avisarCambioLibro],
  );

  return { categorias, cargando, error, recargar, crearCategoria };
}
