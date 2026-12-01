#pragma once

#include "core/error.hpp"
#include <stdexcept>
#include <type_traits>
#include <utility>
#include <variant>

namespace core{
    // Template for when an operation returns a value along with the object and the error
    template <typename T>
    class [[nodiscard]] Result final{
        static_assert( // To reject it in a timely manner when data types are incorrect
            std::is_object_v<T> && !std::is_array_v<T>, "Requires a non-array object type"
        );

    public:
        [[nodiscard]]
        static Result success(T value){
            return Result(
                std::in_place_index<0>,
                std::move(value)
            );
        }

        [[nodiscard]]
        static Result failure(Error error){
            return Result{
                std::in_place_index<1>,
                std::move(error)
            };
        }

        [[nodiscard]]
        bool hasValue() const noexcept{
            return std::get_if<0>(&data_) != nullptr;
        }

        explicit operator bool() const noexcept{
            return hasValue();
        }

        T& value() &{
            auto* result = std::get_if<0>(&data_);
            if(!result){
                throw std::logic_error("Result does not contain a value");
            }

            return *result;
        }

        const T& value() const &{
            const auto* result = std::get_if<0>(&data_);
            if(!result){
                throw std::logic_error("Result does not contain a value");
            }

            return *result;
        }

        T&& value() &&{
            auto* result = std::get_if<0>(&data_);
            if(!result){
                throw std::logic_error("Result does not contain a value");
            }

            return std::move(*result);
        }

        Error& error() &{
            auto* result = std::get_if<1>(&data_);
            if(!result){
                throw std::logic_error("Result does not contain an error");
            }

            return *result;
        }

        const Error& error() const &{
            const auto* result = std::get_if<1>(&data_);
            if(!result){
                throw std::logic_error("Result does not contain an error");
            }

            return *result;
        }

        Error&& error() &&{
            auto* result = std::get_if<1>(&data_);
            if(!result){
                throw std::logic_error("Result does not contain an error");
            }

            return std::move(*result);
        }

    private:
        explicit Result(std::in_place_index_t<0>, T value) :
            data_(std::in_place_index<0>, std::move(value))
        {}

        explicit Result(std::in_place_index_t<1>, Error error) :
            data_(std::in_place_index<1>, std::move(error))
        {}

        std::variant<T, Error> data_;
    };

    // Template for when an operation does not return value due to an invalid status and the error
    template <>
    class [[nodiscard]] Result<void> final{ // Class for when functions do not return a value
    public:
        [[nodiscard]]
        static Result success() noexcept{
            return Result{};
        }

        [[nodiscard]]
        static Result failure(Error error){
            return Result(std::in_place_index<1>, std::move(error));
        }

        bool hasValue() const noexcept{
            return std::get_if<0>(&data_) != nullptr;
        }

        explicit operator bool() const noexcept{
            return hasValue();
        }

        void value() const{
            if(!hasValue()){
                throw std::logic_error("Result does not represent sucess");
            }
        }

        Error& error() &{
            auto* result = std::get_if<1>(&data_);
            if(!result){
                throw std::logic_error("Result does not contain an error");
            }

            return *result;
        }

        const Error& error() const &{
            const auto* result = std::get_if<1>(&data_);
            if(!result){
                throw std::logic_error("Result does not contain an error");
            }

            return *result;
        }

        Error&& error() &&{
            auto* result = std::get_if<1>(&data_);
            if(!result){
                throw std::logic_error("Result does not contain an error");
            }

            return std::move(*result);
        }

    private:
        Result() noexcept :
            data_(std::in_place_index<0>)
        {}

        explicit Result(std::in_place_index_t<1>, Error error) :
            data_(std::in_place_index<1>, std::move(error))
        {}

        // The monostable acts as a void state during normal operation
        std::variant<std::monostate, Error> data_;
    };
}