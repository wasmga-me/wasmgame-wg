on(release){
   !gset.getVolume() ? gset.setVolume(100) : gset.setVolume(0);
   !gset.getVolume() ? mnuc.setVolume(0) : mnuc.setVolume(100);
   gset.start();
}
