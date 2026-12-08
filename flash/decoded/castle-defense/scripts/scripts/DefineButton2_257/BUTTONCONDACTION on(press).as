on(press){
   if(_parent.spellmode == 0)
   {
      _parent.sticksA[mynum].mode = 3;
      startDrag("",1);
   }
   else if(_parent.spellmode == 1)
   {
      _parent.castSpell1(mynum);
   }
   else if(_parent.spellmode == 2)
   {
      _parent.castSpell2(mynum);
   }
   else if(_parent.spellmode == 3)
   {
      _parent.castSpell3(mynum);
   }
}
