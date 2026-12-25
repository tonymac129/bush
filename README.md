# bush Shell

![Bush](https://img.shields.io/badge/Bush-111111?style=for-the-badge&logo=gnubash&logoColor=white)
![Rust](https://img.shields.io/badge/Rust-B7410E?style=for-the-badge&logo=rust&logoColor=white)

bush (**bu**llet **sh**ell) is a fast and simple terminal command line shell for interacting with Linux and Unix systems! It currently supports basic builtin features like `echo`, `type`, and `exit`, as well as the ability to execute commands/executables in your `$PATH`.

## Get Started

To try out bush on your system, simply follow these steps:

1. Clone this repository: `git clone https://github.com/tonymac129/bush.git && cd bush`
2. Change the run script permissions: `chmod +x bush.sh`
3. Make sure you have the Rust toolchain installed, and run the script: `./bush.sh`
4. You're now running the bush shell! Use the table below to find out more about its features

## Commands

| Command            | Usage                                                       |
| :----------------- | :---------------------------------------------------------- |
| echo `[args]`      | Prints out `[args]` in the terminal                         |
| type `command`     | Prints whether `command` is builtin, executable, or unknown |
| `program` `[args]` | Executes `program` found in `$PATH` and passes the `[args]` |
| exit               | Quits the current shell session                             |
