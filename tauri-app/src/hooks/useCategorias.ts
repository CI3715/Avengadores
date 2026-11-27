// useCategorias.ts — Hook que carga el catálogo de categorías (de fábrica + personalizadas) y expone { categorias, cargando, error, recargar, crearCategoria }.
// Lo usa el formulario de movimiento para llenar el selector de categoría.
import { useAlCambiarLibro } from "./useCambiosLibro";
import { useCallback, useEffect, useState } from "react";
import { crearCategoria as crearCategoriaServicio, listarCategorias } from "../servicios/categoriasServicio";
import type { CategoriaDto, CrearCategoriaPayload } from "../tipos/categoria";
import type { ErrorApp } from "../tipos/errores";

export function useCategorias() {
  const [categorias, setCategorias] = useState<CategoriaDto[]>([]);
  const [cargando, setCargando] = useState(true);
  const [error, setError] = useState<ErrorApp | null>(null);

  // Pide al núcleo la lista completa de categorías
  const recargar = useCallback(async () => {
    setCargando(true);
    setError(null);
    try {
      setCategorias(await listarCategorias());
    } catch (e) {
      setError(e as ErrorApp);
    } finally {
      setCargando(false);
    }
  }, []);

  // Carga las categorías al montar el componente que usa el hook
  useEffect(() => {
    recargar();
  }, [recargar]);

  useAlCambiarLibro(recargar, "personal");

  // Crea una categoría personalizada y recarga la lista.
  // Devuelve la categoría creada para que el formulario pueda dejarla seleccionada.
  // Si el núcleo la rechaza (nombre vacío o repetido), lanza el ErrorApp.
  const crearCategoria = useCallback(
    async (payload: CrearCategoriaPayload): Promise<CategoriaDto> => {
      const categoria = await crearCategoriaServicio(payload);
      await recargar();
      return categoria;
    },
    [recargar],
  );

  return { categorias, cargando, error, recargar, crearCategoria };
}
