class Level extends MovieClip
{
   var e1;
   var e2;
   var e3;
   var e4;
   var point;
   var progresNeeded;
   function Level(cradle)
   {
      super();
      this.e1 = int(cradle.attributes.e1);
      this.e2 = int(cradle.attributes.e2);
      this.e3 = int(cradle.attributes.e3);
      this.e4 = int(cradle.attributes.e4);
      this.progresNeeded = int(cradle.attributes.progresNeeded);
      this.point = int(cradle.attributes.point);
   }
}
