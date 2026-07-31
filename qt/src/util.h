#pragma once

#include "cloudsend.h"

#include <cstdint>
#include <functional>
#include <type_traits>
#include <utility>

namespace detail {

// Extracts the parameter list of a callable's operator() and exposes the
// matching std::function type (return value is coerced to void).
template <typename T>
struct function_signature;

template <typename C, typename R, typename... Args>
struct function_signature<R (C::*)(Args...)> {
  using std_function = std::function<void(Args...)>;
};

template <typename C, typename R, typename... Args>
struct function_signature<R (C::*)(Args...) const> {
  using std_function = std::function<void(Args...)>;
};

template <typename T>
struct is_std_function : std::false_type {};

template <typename... Args>
struct is_std_function<std::function<Args...>> : std::true_type {};

template <auto Method, typename C, typename... Args>
cloudsend::Callback<void (*)(void *, Args...)> makeCallbackImpl(C *obj,
                                                               void (C::*)(Args...)) {
  return {reinterpret_cast<uintptr_t>(obj),
          [](void *data, Args... args) {
            (static_cast<C *>(data)->*Method)(static_cast<Args>(args)...);
          },
          nullptr};
}

template <auto Method, typename C, typename... Args>
cloudsend::Callback<void (*)(void *, Args...)> makeCallbackImpl(C *obj,
                                                               void (C::*)(Args...) const) {
  return {reinterpret_cast<uintptr_t>(obj),
          [](void *data, Args... args) {
            (static_cast<const C *>(data)->*Method)(static_cast<Args>(args)...);
          },
          nullptr};
}

}

// Builds a cloudsend::Callback that dispatches to `obj->*Method`.
//
// Usage:
//   makeCallback<&MyClass::accept>(this);
//
// Supports an arbitrary callback signature; the resulting Callback's function
// pointer is `void(*)(void*, Args...)`, where Args are the method's parameters.
template <auto Method, typename C>
auto makeCallback(C *obj) {
  return detail::makeCallbackImpl<Method>(obj, Method);
}

// Builds a cloudsend::Callback from a std::function.
//
// Usage:
//   makeCallback(std::function<void(const char*)>(
//       [state](const char *err) { /* ... */ }));
//
// The std::function is heap-allocated and stored in `data`; `free` deletes it.
// The caller (Rust side) is responsible for invoking `free(data)` exactly once
// to release it.
template <typename... Args>
cloudsend::Callback<void (*)(void *, Args...)> makeCallback(std::function<void(Args...)> fn) {
  auto *heap = new std::function<void(Args...)>(std::move(fn));
  return {reinterpret_cast<uintptr_t>(heap),
          [](void *data, Args... args) {
            (*static_cast<std::function<void(Args...)> *>(data))(static_cast<Args>(args)...);
          },
          [](void *data) { delete static_cast<std::function<void(Args...)> *>(data); }};
}

// Builds a cloudsend::Callback from a lambda or other callable, deducing the
// signature from its operator(). Delegates to the std::function overload above.
//
// Usage:
//   makeCallback([state](const char *err) { /* ... */ });
//
// Limited to callables with a single, non-overloaded, non-generic operator()
// (i.e. no `auto` parameters). std::function is excluded here so it uses the
// dedicated overload.
template <typename F, typename D = std::decay_t<F>,
          std::enable_if_t<!detail::is_std_function<D>::value, int> = 0,
          typename = decltype(&D::operator())>
auto makeCallback(F &&fn) {
  using std_function = typename detail::function_signature<decltype(&D::operator())>::std_function;
  return makeCallback(std_function(std::forward<F>(fn)));
}
