#pragma once

#include <string>

namespace core{
    enum class ErrorCode{
        unknown,
        invalidArgument,
        notFound,
        alreadyExists,
        permissionDenied,
        ioError // Generic fail
    };

    // struct to return the error code and a message to better identification
    struct Error{
        ErrorCode code{ErrorCode::unknown};

        std::string message;
    };
}