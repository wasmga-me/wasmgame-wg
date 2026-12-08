onClipEvent(load){
   function r_menu_1_moreGames()
   {
      getURL("http://www.armorgames.com/", "_blank");
   }
   function r_menu_2_SnubbyLand()
   {
      getURL("http://www.snubbyland.com/", "_blank");
   }
   _root.stop();
   this.stop();
   var r_menu = new ContextMenu();
   r_menu.hideBuiltInItems();
   var r_menu_1 = new ContextMenuItem("More Games",r_menu_1_moreGames);
   r_menu.customItems.push(r_menu_1);
   var r_menu_2 = new ContextMenuItem("Snubby Land",r_menu_2_SnubbyLand);
   r_menu.customItems.push(r_menu_2);
   _root.menu = r_menu;
}
