# ConureOS interactive shell defaults
[[ $- != *i* ]] && return

export PS1='[\u@conure \W]\$ '
export EDITOR=nano
export FLATPAK_USER_DIR=/mnt/nest/apps/flatpak
export CONURE_NEST_DIR=/mnt/nest

alias ll='ls -la --color=auto'
alias sense='conure-sense'
alias nest='nestkeeper status'
alias apps='plumage list'
alias trash='molt list'
alias dash='roost dashboard'
alias shield='unleash status'
