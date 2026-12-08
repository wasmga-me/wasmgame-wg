class org.aswing.DefaultListCellFactory implements org.aswing.ListCellFactory
{
   var cellHeight;
   var sameHeight;
   var shareCelles;
   function DefaultListCellFactory(shareCelles, sameHeight)
   {
      if(shareCelles == undefined)
      {
         shareCelles = true;
      }
      if(sameHeight == undefined)
      {
         sameHeight = true;
      }
      this.shareCelles = shareCelles;
      this.sameHeight = sameHeight;
      this.cellHeight = -1;
   }
   function createNewCell()
   {
      return new org.aswing.DefaultListCell();
   }
   function isAllCellHasSameHeight()
   {
      return this.sameHeight;
   }
   function isShareCells()
   {
      return this.shareCelles;
   }
   function getCellHeight()
   {
      var _loc2_;
      if(this.cellHeight < 0)
      {
         _loc2_ = this.createNewCell();
         _loc2_.setCellValue("JjHhWpqQ1@|");
         this.cellHeight = _loc2_.getCellComponent().getPreferredSize().height;
      }
      return this.cellHeight;
   }
}
