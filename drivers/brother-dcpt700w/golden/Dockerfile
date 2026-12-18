FROM --platform=linux/386 i386/debian:bookworm-slim
COPY dcpt700wlpr-3.0.2-0.i386.deb /tmp/lpr.deb
RUN dpkg -x /tmp/lpr.deb / && rm /tmp/lpr.deb
COPY drivers/brother-dcpt700w/golden/gen-in-container.sh /usr/local/bin/gen
RUN chmod 755 /usr/local/bin/gen
ENTRYPOINT ["/usr/local/bin/gen"]
