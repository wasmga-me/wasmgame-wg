on(press){
   if(spendable >= 2000)
   {
      spendable -= 2000;
      armor += 1000;
      if(armor > armortotal)
      {
         armor = armortotal;
      }
      armorbar.gotoAndStop(101 - int(armor / armortotal * 100));
      SFXrepair3.gotoAndPlay(2);
   }
}
