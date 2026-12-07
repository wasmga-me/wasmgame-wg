class Bonus extends MovieClip
{
   var condition;
   var point;
   var probability;
   function Bonus(dat)
   {
      super();
      this.point = int(dat.attributes.point);
      this.probability = int(dat.attributes.probability);
      this.condition = dat.attributes.namemc;
   }
}
