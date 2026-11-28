// gen <out> <mode 0=v3 1=v2 2=pwg 3=v1> <seed> <pages>
#include <cups/raster.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <fcntl.h>
#include <unistd.h>
static unsigned rnd(void){return (unsigned)random();}
int main(int argc,char**argv){
  int fd=open(argv[1],O_WRONLY|O_CREAT|O_TRUNC,0644);
  int mode=atoi(argv[2]); srandom(atoi(argv[3])); int pages=atoi(argv[4]);
  cups_mode_t m = mode==0?CUPS_RASTER_WRITE:mode==1?CUPS_RASTER_WRITE_COMPRESSED:mode==2?CUPS_RASTER_WRITE_PWG:CUPS_RASTER_WRITE;
  cups_raster_t*r=cupsRasterOpen(fd,m);
  const char*sizes[]={"A4","Letter","EnvC5","EnvPRC5","Legal","Bogus","A6","Executive"};
  const char*types[]={"PLAIN","THICK","ENV","","TRANS"};
  for(int p=0;p<pages;p++){
    cups_page_header2_t h; memset(&h,0,sizeof h);
    int res[]={300,600,1200}; int rr=res[rnd()%3];
    h.HWResolution[0]=h.HWResolution[1]=rr;
    h.cupsWidth = 8 + rnd()%(p%3==0 ? 9000 : 600);
    h.cupsHeight = 1 + rnd()%(p%2? 3000:300);
    h.cupsBitsPerColor=1; h.cupsBitsPerPixel=1; h.cupsBytesPerLine=(h.cupsWidth+7)/8;
    h.cupsColorSpace=CUPS_CSPACE_K; h.cupsColorOrder=CUPS_ORDER_CHUNKED; h.cupsNumColors=1;
    h.NumCopies=rnd()%4; h.Duplex=rnd()%2; h.MediaPosition=rnd()%8;
    h.cupsInteger[10]=rnd()%2;
    h.cupsInteger[13]=rnd()%3;
    if (rnd()%3==0 && p>0) { /* keep params same as before sometimes */ }
    strcpy(h.MediaType,types[rnd()%5]); strcpy(h.cupsPageSizeName,sizes[rnd()%8]);
    if (mode==3 && rnd()%2) h.cupsNumColors=0;
    cupsRasterWriteHeader2(r,&h);
    unsigned bpl=h.cupsBytesPerLine; unsigned char*line=calloc(bpl,1),*prev=calloc(bpl,1);
    int style=rnd()%5;
    for(unsigned y=0;y<h.cupsHeight;y++){
      switch(style){
        case 0: for(unsigned i=0;i<bpl;i++) line[i]=rnd(); break; // noise
        case 1: memcpy(line,prev,bpl); for(int k=rnd()%6;k>0;k--){unsigned i=rnd()%bpl; line[i]=rnd()%4?rnd():0;} break; // sparse edits
        case 2: memset(line,0,bpl); if(y%7<3) for(unsigned i=rnd()%bpl;i<bpl && rnd()%50;i++) line[i]= (rnd()%3)?0xff:rnd(); break; // runs
        case 3: memset(line,0,bpl); break; // blank
        default: for(unsigned i=0;i<bpl;i++) line[i]= ((i/(1+rnd()%40))%2)? (rnd()%8? 0xff:rnd()):0; // text-ish
      }
      cupsRasterWritePixels(r,line,bpl); memcpy(prev,line,bpl);
    }
    free(line); free(prev);
  }
  cupsRasterClose(r); close(fd); return 0;
}
