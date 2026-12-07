class Cell
{
   var creepCount;
   var nextCellLR;
   var nextCellUD;
   var parentCellsLR;
   var parentCellsUD;
   var pathID;
   var rangeTowers;
   function Cell()
   {
      this.ClearPath(true);
      this.ClearPath(false);
      this.creepCount = 0;
      this.rangeTowers = [];
   }
   function AddRangeTower(t, partial)
   {
      this.rangeTowers.push({id:t.id,tower:t,partial:partial});
   }
   function RemoveRangeTower(t)
   {
      var _loc2_ = 0;
      while(_loc2_ < this.rangeTowers.length)
      {
         if(this.rangeTowers[_loc2_].id == t.id)
         {
            this.rangeTowers.splice(_loc2_,1);
            break;
         }
         _loc2_ = _loc2_ + 1;
      }
   }
   function ClearPath(LR)
   {
      if(LR)
      {
         this.parentCellsLR = [];
         this.nextCellLR = undefined;
      }
      else
      {
         this.parentCellsUD = [];
         this.nextCellUD = undefined;
      }
      this.pathID = 0;
   }
}
