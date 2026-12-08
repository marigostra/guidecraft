
#include"os.h"
#include"Bus.h"
#include"Funcs.h"

#define CONTROL_BLOCK_SIZE 4096

using namespace GuideCraft;
using namespace std;

void Bus::openMaster()
{
  Funcs f;
  shmControlFd = f.shmOpen(getControlShmName(),  O_CREAT | O_RDWR, 0600);
  f.fTruncate(shmControlFd, CONTROL_BLOCK_SIZE);
}

void Bus::openClient()
{
}

void Bus::close()
{
}


string Bus::getControlShmName() const
{
  return string("GuideCraft-control-") + name;
}
