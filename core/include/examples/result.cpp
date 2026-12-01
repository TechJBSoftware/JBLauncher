#include "core/result.hpp"
#include <filesystem>
#include <iostream>
#include <cstdint>
#include <system_error>

using namespace core;

Result<std::uintmax_t> fileSize(const std::filesystem::path& path){
    std::error_code ec;
    auto size = std::filesystem::file_size(path, ec);

    if(ec == std::errc::no_such_file_or_directory){
        return Result<std::uintmax_t>::failure(Error{ErrorCode::notFound, "File not found"});
    }

    if(ec){
        return Result<std::uintmax_t>::failure(Error{ErrorCode::ioError, "Could not read size"});
    }

    return Result<std::uintmax_t>::success(size);
}

Result<void> createDirectory(const std::filesystem::path& path){
    std::error_code ec;
    const bool created = std::filesystem::create_directory(path, ec);

    if(ec){
        return Result<void>::failure({
            ErrorCode::ioError,
            "Unable to create directory"
        });
    }

    if(!created){
        return Result<void>::failure({
            ErrorCode::alreadyExists,
            "Target already exists"
        });
    }

    return Result<void>::success();
}

int main(){
    auto r = fileSize("foto.png");
    if(r){
        std::cout<<"size: "<<r.value()<<'\n';
    } else{
        std::cout<<"error: "<<r.error().message<<'\n';
    }

    auto directory = createDirectory("output");
    if(!directory){
        std::cout<"Directory error: "<<directory.error().message<<'\n';
    }

    return 0;
}